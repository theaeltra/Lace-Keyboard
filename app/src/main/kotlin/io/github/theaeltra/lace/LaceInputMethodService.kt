package io.github.theaeltra.lace

import android.content.ClipboardManager
import android.content.SharedPreferences
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.text.InputType
import android.view.HapticFeedbackConstants
import android.view.InputDevice
import android.view.KeyCharacterMap
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.MarginLayoutParams
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.TextView
import android.widget.Toast

class LaceInputMethodService : InputMethodService(), KeyboardView.Listener, EmojiPanel.Listener {
    private val handler = Handler(Looper.getMainLooper())
    private val tick = Runnable { runEngine { NativeEngine.tick(it, SystemClock.uptimeMillis()) } }
    private val checkWord = Runnable { if (cursorLeftWord()) forgetWord() }

    /** 0 when there is no engine. */
    private var engine = 0L
    private var keyboard: KeyboardView? = null
    private var pastePanel: View? = null
    private var pendingPaste: String? = null
    private var emojiPanel: EmojiPanel? = null

    private var isTerminal = false
    private var hasSelection = false
    private var cursorMode = false
    private var isPassword = false
    private var fieldAllowsSuggestions = false
    private var suggestionsOn = true
    private val allowSuggestions get() = suggestionsOn && fieldAllowsSuggestions

    private val preferences by lazy { Preferences.open(this) }

    /** Kept in a field, because Android holds this listener weakly. */
    private val onPreferenceChanged = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        if (key == Preferences.SUGGESTIONS) {
            readPreferences()
            refreshSuggestions()
        }
    }

    /** The word the engine is following. Never stored or logged. */
    private var word = ""

    override fun onCreate() {
        super.onCreate()
        readPreferences()
        preferences.registerOnSharedPreferenceChangeListener(onPreferenceChanged)
    }

    private fun readPreferences() {
        suggestionsOn = preferences.getBoolean(Preferences.SUGGESTIONS, true)
        keyboard?.showBar = suggestionsOn
    }

    override fun onCreateInputView(): View {
        keyboard = null
        pastePanel = null
        emojiPanel = null
        pendingPaste = null
        // Rotation recreates the view, and a new engine keeps both in the same state.
        discardEngine()
        val layout = try {
            val json = assets.open("layout.json").bufferedReader().use { it.readText() }
            engine = NativeEngine.create(json)
            KeyboardLayout.parse(json)
        } catch (_: Exception) {
            return createErrorView()
        } catch (_: LinkageError) {
            return createErrorView()
        }

        window.window?.let {
            @Suppress("DEPRECATION")
            it.navigationBarColor = layout.colors.background
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) it.isNavigationBarContrastEnforced = false
        }
        val root = layoutInflater.inflate(R.layout.keyboard, null) as ViewGroup
        keyboard = KeyboardView(this, layout, this).also {
            it.showPreviews = !isPassword
            it.showBar = suggestionsOn
            root.addView(it, 0)
        }
        emojiPanel = EmojiPanel(this, layout.colors, this).also {
            it.visibility = View.GONE
            root.addView(it)
        }
        pastePanel = root.findViewById<View>(R.id.paste_panel).also { it.setBackgroundColor(layout.colors.background) }
        root.findViewById<Button>(R.id.paste_confirm).setOnClickListener {
            val text = pendingPaste
            closePastePanel()
            if (text != null) insertPaste(text)
        }
        root.findViewById<Button>(R.id.paste_cancel).setOnClickListener { closePastePanel() }
        return root
    }

    private fun createErrorView(): View {
        val view = layoutInflater.inflate(R.layout.keyboard_error, null)
        view.findViewById<Button>(R.id.switch_keyboard).setOnClickListener {
            getSystemService(InputMethodManager::class.java).showInputMethodPicker()
        }
        return view
    }

    // Fullscreen mode would cover the terminal in landscape.
    override fun onEvaluateFullscreenMode(): Boolean = false

    override fun onStartInput(info: EditorInfo, restarting: Boolean) {
        super.onStartInput(info, restarting)
        isTerminal = info.inputType and InputType.TYPE_MASK_CLASS == 0
        hasSelection = info.initialSelStart != info.initialSelEnd
        isPassword = !isTerminal && isPasswordType(info.inputType)
        fieldAllowsSuggestions = isTerminal ||
            (!isPassword && info.inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS == 0)
        keyboard?.showPreviews = !isPassword
        // Apps can restart input in the same field between two fast key presses.
        if (restarting) refreshSuggestions() else resetEngine()
    }

    private fun isPasswordType(inputType: Int): Boolean {
        val variation = inputType and InputType.TYPE_MASK_VARIATION
        return when (inputType and InputType.TYPE_MASK_CLASS) {
            InputType.TYPE_CLASS_TEXT ->
                variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD

            InputType.TYPE_CLASS_NUMBER -> variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD
            else -> false
        }
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
        hasSelection = newSelStart != newSelEnd
        // Waits for a pause, because key presses still on their way look like a mismatch.
        handler.removeCallbacks(checkWord)
        if (allowSuggestions && !isTerminal) handler.postDelayed(checkWord, WORD_CHECK_DELAY_MS)
    }

    /** True if a tap or the app moved the cursor away from the word Lace is following. */
    private fun cursorLeftWord(): Boolean {
        if (hasSelection) return true
        val before = currentInputConnection?.getTextBeforeCursor(word.length + 1, 0) ?: return false
        if (!before.endsWith(word)) return true
        val previous = before.getOrNull(before.length - word.length - 1) ?: return false
        return previous.isLetterOrDigit() || previous == '_'
    }

    override fun onFinishInputView(finishingInput: Boolean) {
        super.onFinishInputView(finishingInput)
        resetEngine()
    }

    override fun onFinishInput() {
        super.onFinishInput()
        resetEngine()
    }

    override fun onDestroy() {
        preferences.unregisterOnSharedPreferenceChangeListener(onPreferenceChanged)
        discardEngine()
        super.onDestroy()
    }

    override fun onTouch(phase: Int, pointer: Int, xDp: Float, yDp: Float, timeMs: Long) {
        runEngine { NativeEngine.touch(it, phase, pointer, xDp, yDp, timeMs) }
    }

    override fun onWidthChanged(widthDp: Float) {
        runEngine {
            NativeEngine.resize(it, widthDp)
            null
        }
    }

    override fun onSuggestion(index: Int) {
        if (!isTerminal && cursorLeftWord()) return forgetWord()
        vibrate(Protocol.HAPTIC_KEY_PRESS)
        runEngine { NativeEngine.accept(it, index) }
    }

    override fun onEmoji(emoji: String) {
        vibrate(Protocol.HAPTIC_KEY_PRESS)
        currentInputConnection?.commitText(emoji, 1)
        val options = currentInputEditorInfo?.imeOptions ?: 0
        if (!isPassword && options and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING == 0) {
            val recent = EmojiList.addRecent(recentEmoji(), emoji).joinToString(" ")
            preferences.edit().putString(Preferences.RECENT_EMOJI, recent).apply()
        }
        if (emojiPanel?.searching != true) forgetWord()
    }

    override fun onEmojiBackspace() {
        vibrate(Protocol.HAPTIC_KEY_PRESS)
        sendNamedKey(Protocol.KEY_BACKSPACE, 0)
    }

    override fun recentEmoji(): List<String> =
        preferences.getString(Preferences.RECENT_EMOJI, "").orEmpty().split(' ').filter { it.isNotEmpty() }

    override fun onEmojiClosed() {
        emojiPanel?.close()
        moveKeyboardDown(0)
    }

    override fun onEmojiSearch() {
        val board = keyboard ?: return
        val panel = emojiPanel ?: return
        // The strip covers the suggestion bar, which is not needed while searching.
        moveKeyboardDown(panel.openSearch(board.paddingLeft, board.paddingRight) - board.barHeight)
    }

    override fun onEmojiSearchClosed() {
        openEmojiPanel()
        forgetWord()
    }

    private fun moveKeyboardDown(margin: Int) {
        val board = keyboard ?: return
        val params = board.layoutParams as MarginLayoutParams
        if (params.topMargin == margin) return
        params.topMargin = margin
        board.layoutParams = params
    }

    /** While searching, keys edit the search. Returns false for actions that are not key output. */
    private fun typeInSearch(kind: Int, value: Int): Boolean {
        val panel = emojiPanel ?: return false
        if (!panel.searching) return false
        when (kind) {
            Protocol.TEXT -> panel.type(value)
            Protocol.NAMED_KEY -> when (value) {
                Protocol.KEY_BACKSPACE -> panel.deleteLast()
                Protocol.KEY_ENTER -> panel.pickFirst()
                Protocol.KEY_ESCAPE -> closeSearchLater()
            }
            Protocol.EMOJI -> closeSearchLater()
            Protocol.CHAR_KEY, Protocol.PASTE -> Unit
            else -> return false
        }
        return true
    }

    /** Waits until the engine call that asked for this is done. */
    private fun closeSearchLater() {
        handler.post { if (emojiPanel?.searching == true) onEmojiSearchClosed() }
    }

    private fun openEmojiPanel() {
        val board = keyboard ?: return
        moveKeyboardDown(0)
        emojiPanel?.open(board.height, board.paddingLeft, board.paddingRight, board.paddingBottom)
    }

    private fun resetEngine() {
        handler.removeCallbacks(checkWord)
        closePastePanel()
        onEmojiClosed()
        runEngine(refresh = true) { NativeEngine.reset(it) }
    }

    private fun forgetWord() {
        runEngine(refresh = true) {
            NativeEngine.forgetWord(it)
            null
        }
    }

    private fun refreshSuggestions() = runEngine(refresh = true) { null }

    /** Suggestions can only change with an action, unless [refresh] says otherwise. */
    private inline fun runEngine(refresh: Boolean = false, call: (Long) -> IntArray?) {
        val handle = engine
        if (handle == 0L) return
        var typed: List<String>? = null
        val actions = try {
            val result = call(handle)
            if (refresh || result != null) typed = NativeEngine.suggestions(handle).split('\n')
            handler.removeCallbacks(tick)
            val deadline = NativeEngine.nextDeadline(handle)
            if (deadline != Protocol.NO_DEADLINE) handler.postAtTime(tick, deadline)
            result
        } catch (_: RuntimeException) {
            return onEngineFailed()
        } catch (_: LinkageError) {
            return onEngineFailed()
        }
        if (actions != null) perform(actions)
        if (typed != null) {
            word = typed.first()
            keyboard?.showSuggestions(if (allowSuggestions) typed.drop(1) else emptyList())
        }
    }

    private fun onEngineFailed() {
        discardEngine()
        keyboard = null
        emojiPanel = null
        handler.post { setInputView(createErrorView()) }
    }

    private fun discardEngine() {
        handler.removeCallbacks(tick)
        handler.removeCallbacks(checkWord)
        cursorMode = false
        word = ""
        val handle = engine
        engine = 0L
        if (handle == 0L) return
        try {
            NativeEngine.destroy(handle)
        } catch (_: RuntimeException) {
            // The handle is already forgotten, so there is nothing left to clean up.
        }
    }

    private fun perform(actions: IntArray) {
        for (i in actions.indices step 3) {
            val value = actions[i + 1]
            val extra = actions[i + 2]
            if (typeInSearch(actions[i], value)) continue
            when (val kind = actions[i]) {
                Protocol.TEXT -> typeText(value)
                Protocol.CHAR_KEY -> sendCharKey(value, extra)
                Protocol.NAMED_KEY -> sendNamedKey(value, extra)
                Protocol.PASTE -> paste()
                Protocol.EMOJI -> openEmojiPanel()
                Protocol.HAPTIC -> vibrate(value)
                else -> {
                    if (kind == Protocol.CURSOR_MODE) cursorMode = value != 0
                    keyboard?.show(kind, value, extra)
                }
            }
        }
    }

    private fun typeText(codePoint: Int) {
        currentInputConnection?.commitText(String(Character.toChars(codePoint)), 1)
    }

    private fun sendCharKey(codePoint: Int, mods: Int) {
        val key = KeyCodes.find(codePoint)
        if (key == KeyCodes.NONE) return typeText(codePoint)
        val shift = if (key and KeyCodes.SHIFT != 0) Protocol.MOD_SHIFT else 0
        sendKey(key and KeyCodes.SHIFT.inv(), mods or shift)
    }

    private fun sendNamedKey(key: Int, mods: Int) {
        val connection = currentInputConnection ?: return
        if (!isTerminal) {
            if (key == Protocol.KEY_ENTER && mods == 0 && performEnterAction(connection)) return
            if (wouldLeaveField(connection, key)) return
        }
        val code = when (key) {
            Protocol.KEY_ESCAPE -> KeyEvent.KEYCODE_ESCAPE
            Protocol.KEY_TAB -> KeyEvent.KEYCODE_TAB
            Protocol.KEY_ENTER -> KeyEvent.KEYCODE_ENTER
            Protocol.KEY_BACKSPACE -> KeyEvent.KEYCODE_DEL
            Protocol.KEY_FORWARD_DELETE -> KeyEvent.KEYCODE_FORWARD_DEL
            Protocol.KEY_LEFT -> KeyEvent.KEYCODE_DPAD_LEFT
            Protocol.KEY_DOWN -> KeyEvent.KEYCODE_DPAD_DOWN
            Protocol.KEY_UP -> KeyEvent.KEYCODE_DPAD_UP
            Protocol.KEY_RIGHT -> KeyEvent.KEYCODE_DPAD_RIGHT
            Protocol.KEY_HOME -> KeyEvent.KEYCODE_MOVE_HOME
            Protocol.KEY_END -> KeyEvent.KEYCODE_MOVE_END
            Protocol.KEY_PAGE_UP -> KeyEvent.KEYCODE_PAGE_UP
            Protocol.KEY_PAGE_DOWN -> KeyEvent.KEYCODE_PAGE_DOWN
            in Protocol.KEY_FUNCTION + 1..Protocol.KEY_FUNCTION + 12 ->
                KeyEvent.KEYCODE_F1 + key - Protocol.KEY_FUNCTION - 1

            else -> return
        }
        sendKey(code, mods)
    }

    /** Runs the field's Search, Send, or similar action, if it has one. */
    private fun performEnterAction(connection: InputConnection): Boolean {
        val options = currentInputEditorInfo?.imeOptions ?: return false
        val action = options and EditorInfo.IME_MASK_ACTION
        if (options and EditorInfo.IME_FLAG_NO_ENTER_ACTION != 0) return false
        if (action == EditorInfo.IME_ACTION_NONE || action == EditorInfo.IME_ACTION_UNSPECIFIED) return false
        return connection.performEditorAction(action)
    }

    /** In a normal text field, an arrow key with no text on that side moves focus away. */
    private fun wouldLeaveField(connection: InputConnection, key: Int): Boolean {
        if (hasSelection) return false
        val side = when (key) {
            Protocol.KEY_LEFT -> connection.getTextBeforeCursor(1, 0)
            Protocol.KEY_RIGHT -> connection.getTextAfterCursor(1, 0)
            Protocol.KEY_UP -> if (cursorMode) connection.getTextBeforeCursor(1, 0) else null
            Protocol.KEY_DOWN -> if (cursorMode) connection.getTextAfterCursor(1, 0) else null
            else -> null
        }
        return side != null && side.isEmpty()
    }

    private fun sendKey(code: Int, mods: Int) {
        val connection = currentInputConnection ?: return
        var meta = 0
        if (mods and Protocol.MOD_CTRL != 0) meta = meta or KeyEvent.META_CTRL_ON or KeyEvent.META_CTRL_LEFT_ON
        if (mods and Protocol.MOD_ALT != 0) meta = meta or KeyEvent.META_ALT_ON or KeyEvent.META_ALT_LEFT_ON
        if (mods and Protocol.MOD_SHIFT != 0) meta = meta or KeyEvent.META_SHIFT_ON or KeyEvent.META_SHIFT_LEFT_ON
        val now = SystemClock.uptimeMillis()
        for (action in intArrayOf(KeyEvent.ACTION_DOWN, KeyEvent.ACTION_UP)) {
            connection.sendKeyEvent(
                KeyEvent(
                    now, now, action, code, 0, meta,
                    KeyCharacterMap.VIRTUAL_KEYBOARD, 0,
                    KeyEvent.FLAG_SOFT_KEYBOARD or KeyEvent.FLAG_KEEP_TOUCH_MODE,
                    InputDevice.SOURCE_KEYBOARD,
                ),
            )
        }
    }

    private fun vibrate(kind: Int) {
        val constant = when (kind) {
            Protocol.HAPTIC_CURSOR_START -> HapticFeedbackConstants.LONG_PRESS
            else -> HapticFeedbackConstants.KEYBOARD_TAP
        }
        keyboard?.performHapticFeedback(constant)
    }

    private fun paste() {
        val clip = getSystemService(ClipboardManager::class.java).primaryClip
        val text = if (clip != null && clip.itemCount > 0) clip.getItemAt(0).text?.toString() else null
        if (text.isNullOrEmpty()) {
            Toast.makeText(this, R.string.paste_no_text, Toast.LENGTH_SHORT).show()
            return
        }
        val panel = pastePanel
        if (!isTerminal || panel == null || text.none { it == '\n' || it == '\r' }) return insertPaste(text)
        val lines = text.lines().size
        panel.findViewById<TextView>(R.id.paste_message).text =
            resources.getQuantityString(R.plurals.paste_message, lines, lines)
        pendingPaste = text
        panel.visibility = View.VISIBLE
    }

    private fun insertPaste(text: String) {
        val connection = currentInputConnection ?: return
        if (!connection.commitText(text, 1)) {
            Toast.makeText(this, R.string.paste_failed, Toast.LENGTH_SHORT).show()
        }
    }

    private fun closePastePanel() {
        pendingPaste = null
        pastePanel?.visibility = View.GONE
    }

    private companion object {
        const val WORD_CHECK_DELAY_MS = 150L
    }
}

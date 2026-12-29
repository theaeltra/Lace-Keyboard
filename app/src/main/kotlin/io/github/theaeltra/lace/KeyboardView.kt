package io.github.theaeltra.lace

import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Typeface
import android.os.Build
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import io.github.theaeltra.lace.KeyboardLayout.Face
import io.github.theaeltra.lace.KeyboardLayout.Key
import kotlin.math.max
import kotlin.math.min

/** Draws the keyboard and passes touches on. `design/render.js` is the drawing reference. */
@SuppressLint("ViewConstructor")
internal class KeyboardView(
    context: Context,
    private val layout: KeyboardLayout,
    private val listener: Listener,
) : View(context) {
    interface Listener {
        fun onTouch(phase: Int, pointer: Int, xDp: Float, yDp: Float, timeMs: Long)

        fun onWidthChanged(widthDp: Float)

        fun onSuggestion(index: Int)
    }

    private class KeyState(val key: Key) {
        val modifier = when (key.id) {
            "ctrl" -> Protocol.MOD_CTRL
            "alt" -> Protocol.MOD_ALT
            "shift" -> Protocol.MOD_SHIFT
            else -> 0
        }
        val isLetter = key.id.length == 1 && key.id[0] in 'a'..'z'
        val shiftedLabel = if (isLetter) key.base.label?.uppercase() else null
        var pressed = false
        var modifierState = Protocol.STATE_OFF

        /** Preview labels are fixed on press, because the layer or Shift can change before release. */
        var preview: String? = null
        var flickPreview: String? = null
        var flicked = false
        var pressedAt = 0L
        var releasedAt = 0L
    }

    private val density = resources.displayMetrics.density
    private val colors = layout.colors
    private val keys = layout.keys.map(::KeyState)
    private var symbols = false
    private var shifted = false
    private var cursorMode = false
    private var widthDp = 0f

    /** Off in password fields, where a large label is easy to read over a shoulder. */
    var showPreviews = true

    private var suggestions = emptyList<String>()

    /** Bit per pointer that went down in the bar. The engine never sees these. */
    private var barPointers = 0
    private var barPointer = -1
    private var barSlot = -1
    private var barWord = ""

    /** Below 1 only on short screens, until landscape has its own layout. */
    private val scaleY = min(
        1f,
        resources.configuration.screenHeightDp * MAX_SCREEN_SHARE / layout.heightDp,
    )

    private val fullBarDp = layout.suggestionBarDp.takeIf {
        it + layout.heightDp <= resources.configuration.screenHeightDp * MAX_SCREEN_SHARE
    } ?: 0f

    private var barDp = fullBarDp

    /** False when suggestions are turned off, which gives the space back to the app. */
    var showBar = true
        set(value) {
            field = value
            barDp = if (value) fullBarDp else 0f
            requestLayout()
            invalidate()
        }

    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val text = Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG).apply {
        textAlign = Paint.Align.CENTER
        typeface = Typeface.SANS_SERIF
    }

    init {
        isHapticFeedbackEnabled = true
        contentDescription = context.getString(R.string.app_name)
    }

    /** Applies an action that only changes how the keyboard looks. */
    fun show(kind: Int, value: Int, extra: Int) {
        when (kind) {
            Protocol.PRESS -> press(keys[value])
            Protocol.RELEASE -> release(keys[value])
            Protocol.FLICK -> keys[value].flicked = extra != 0
            Protocol.LAYER -> symbols = value == Protocol.LAYER_SYMBOLS
            Protocol.CURSOR_MODE -> cursorMode = value != 0
            Protocol.MODIFIER -> {
                for (key in keys) if (key.modifier == value) key.modifierState = extra
                if (value == Protocol.MOD_SHIFT) shifted = extra != Protocol.STATE_OFF
            }
        }
        invalidate()
    }

    /** Up to three words. An empty list leaves the bar blank, so the keyboard keeps its height. */
    fun showSuggestions(words: List<String>) {
        if (words == suggestions) return
        suggestions = words
        invalidate()
    }

    private fun press(state: KeyState) {
        state.pressed = true
        state.flicked = false
        state.pressedAt = SystemClock.uptimeMillis()
        val face = faceOf(state)
        val label = labelOf(state, face)
        val previewed = showPreviews && label?.length == 1
        state.preview = if (previewed) label else null
        state.flickPreview = if (previewed) face.flick else null
    }

    private fun release(state: KeyState) {
        state.pressed = false
        state.releasedAt = SystemClock.uptimeMillis()
        if (!ValueAnimator.areAnimatorsEnabled()) state.preview = null
    }

    private fun faceOf(state: KeyState): Face =
        if (symbols && state.key.symbols != null) state.key.symbols else state.key.base

    private fun labelOf(state: KeyState, face: Face): String? =
        (if (shifted && face === state.key.base) state.shiftedLabel else null) ?: face.label

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        requestApplyInsets()
    }

    override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            // System bars include the row where Android draws its own keyboard buttons.
            val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            setPadding(bars.left, 0, bars.right, bottomSpace(bars.bottom))
        } else {
            @Suppress("DEPRECATION")
            setPadding(insets.systemWindowInsetLeft, 0, insets.systemWindowInsetRight, bottomSpace(insets.systemWindowInsetBottom))
        }
        return insets
    }

    /** With gesture navigation the reported inset can be smaller than the buttons drawn there. */
    private fun bottomSpace(inset: Int): Int =
        if (inset == 0) 0 else max(inset, (SYSTEM_BUTTONS_DP * density).toInt()) + (BOTTOM_GAP_DP * density).toInt()

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val height = ((barDp + layout.heightDp * scaleY) * density).toInt() + paddingTop + paddingBottom
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), height)
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        val newWidthDp = (right - left - paddingLeft - paddingRight) / density
        if (newWidthDp > 0 && newWidthDp != widthDp) {
            widthDp = newWidthDp
            listener.onWidthChanged(newWidthDp)
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                if (event.actionMasked == MotionEvent.ACTION_DOWN) barPointers = 0
                if (!pressBar(event, event.actionIndex)) send(Protocol.PHASE_DOWN, event, event.actionIndex)
            }

            MotionEvent.ACTION_MOVE -> sendAll(Protocol.PHASE_MOVE, event)

            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                val canceled = event.flags and MotionEvent.FLAG_CANCELED != 0
                if (!releaseBar(event, event.actionIndex, canceled)) {
                    send(if (canceled) Protocol.PHASE_CANCEL else Protocol.PHASE_UP, event, event.actionIndex)
                }
            }

            MotionEvent.ACTION_CANCEL -> {
                sendAll(Protocol.PHASE_CANCEL, event)
                barPointers = 0
                clearBarPress()
            }
        }
        return true
    }

    private fun pressBar(event: MotionEvent, index: Int): Boolean {
        if (event.getY(index) >= paddingTop + barDp * density) return false
        val pointer = event.getPointerId(index)
        barPointers = barPointers or (1 shl pointer)
        val slot = barSlotAt(event.getX(index))
        if (!cursorMode && slot < suggestions.size) {
            barPointer = pointer
            barSlot = slot
            barWord = suggestions[slot]
            invalidate()
        }
        return true
    }

    /** Accepts the word only if it is still the one the finger went down on. */
    private fun releaseBar(event: MotionEvent, index: Int, canceled: Boolean): Boolean {
        val pointer = event.getPointerId(index)
        if (barPointers and (1 shl pointer) == 0) return false
        barPointers = barPointers and (1 shl pointer).inv()
        if (pointer != barPointer) return true
        val slot = barSlot
        val unchanged = suggestions.getOrNull(slot) == barWord
        clearBarPress()
        val onSlot = event.getY(index) < paddingTop + barDp * density && barSlotAt(event.getX(index)) == slot
        if (!canceled && unchanged && onSlot) listener.onSuggestion(slot)
        return true
    }

    private fun clearBarPress() {
        barPointer = -1
        barSlot = -1
        invalidate()
    }

    private fun barSlotAt(x: Float): Int =
        ((x - paddingLeft) / density / widthDp * SUGGESTION_SLOTS).toInt().coerceIn(0, SUGGESTION_SLOTS - 1)

    private fun sendAll(phase: Int, event: MotionEvent) {
        for (index in 0 until event.pointerCount) send(phase, event, index)
    }

    private fun send(phase: Int, event: MotionEvent, index: Int) {
        val pointer = event.getPointerId(index)
        if (barPointers and (1 shl pointer) != 0) return
        val x = (event.getX(index) - paddingLeft) / density
        val y = ((event.getY(index) - paddingTop) / density - barDp) / scaleY
        listener.onTouch(phase, pointer, x, y, event.eventTime)
    }

    override fun onDraw(canvas: Canvas) {
        canvas.drawColor(colors.background)
        canvas.translate(paddingLeft.toFloat(), paddingTop.toFloat())
        canvas.scale(density, density)
        if (barDp > 0) drawSuggestions(canvas)
        for (key in keys) drawKey(canvas, key)
        // Last, so a preview covers the keys around it.
        for (key in keys) drawPreview(canvas, key)
    }

    private fun drawSuggestions(canvas: Canvas) {
        val slotWidth = widthDp / SUGGESTION_SLOTS
        val centerY = barDp / 2 + 1f
        for (i in suggestions.indices) {
            val left = i * slotWidth
            if (i == barSlot) {
                fill.color = colors.keyPressed
                canvas.drawRoundRect(
                    left + 3f, 4f, left + slotWidth - 3f, barDp - 2f,
                    layout.cornerRadius, layout.cornerRadius, fill,
                )
            } else if (i > 0 && i - 1 != barSlot) {
                fill.color = colors.keyPressed
                canvas.drawRect(left - 0.5f, centerY - 8f, left + 0.5f, centerY + 8f, fill)
            }
            val word = suggestions[i]
            text.textSize = SUGGESTION_SIZE
            val size = SUGGESTION_SIZE * min(1f, (slotWidth - 16f) / text.measureText(word))
            drawText(canvas, word, left + slotWidth / 2, centerY, size, colors.label)
        }
    }

    private fun drawPreview(canvas: Canvas, state: KeyState) {
        val preview = state.preview ?: return
        var scale = 1f
        var alpha = 255
        if (ValueAnimator.areAnimatorsEnabled()) {
            val now = SystemClock.uptimeMillis()
            val shown = (now - state.pressedAt).toFloat() / PREVIEW_IN_MS
            if (shown < 1f) {
                val rest = 1f - max(0f, shown)
                scale = 1f - 0.3f * rest * rest
            }
            if (!state.pressed) {
                // A fast tap still shows the whole preview before it fades.
                val fadeStart = max(state.releasedAt, state.pressedAt + PREVIEW_IN_MS)
                val faded = max(0f, (now - fadeStart).toFloat() / PREVIEW_OUT_MS)
                if (faded >= 1f) {
                    state.preview = null
                    return
                }
                alpha = (255 * (1f - faded)).toInt()
            }
            if (shown < 1f || !state.pressed) postInvalidateOnAnimation()
        }

        val key = state.key
        val unit = widthDp / layout.columns
        val centerX = (key.x + key.width / 2) * unit
        val width = max(key.width * unit - layout.gapX + 12f, 44f)
        val left = (centerX - width / 2).coerceIn(2f, max(2f, widthDp - 2f - width))
        val top = max(0f, barDp + key.y * scaleY + layout.gapY / 2 - PREVIEW_HEIGHT - 4f)
        val flick = if (state.flicked) state.flickPreview else null
        val label = flick ?: preview

        canvas.save()
        canvas.scale(scale, scale, centerX, top + PREVIEW_HEIGHT)
        fill.color = withAlpha(if (flick != null) colors.accent else colors.keyPressed, alpha)
        canvas.drawRoundRect(left, top, left + width, top + PREVIEW_HEIGHT, PREVIEW_RADIUS, PREVIEW_RADIUS, fill)
        drawText(
            canvas, label, left + width / 2, top + PREVIEW_HEIGHT / 2, if (label.length > 1) 16f else 28f,
            withAlpha(if (flick != null) colors.onAccent else colors.label, alpha),
        )
        canvas.restore()
    }

    private fun drawKey(canvas: Canvas, state: KeyState) {
        val key = state.key
        val unit = widthDp / layout.columns
        val left = key.x * unit + layout.gapX / 2
        val top = barDp + key.y * scaleY + layout.gapY / 2
        val width = key.width * unit - layout.gapX
        val height = key.height * scaleY - layout.gapY
        val centerX = left + width / 2
        val centerY = top + height / 2

        val steering = cursorMode && key.trackpad
        val alpha = if (cursorMode && !steering && state.modifier == 0) DIMMED_ALPHA else 255
        val locked = state.modifierState == Protocol.STATE_LOCKED
        val accent = steering || (locked && !state.pressed)
        val foreground = withAlpha(
            when {
                accent -> colors.onAccent
                state.pressed -> colors.label
                else -> key.style.label
            },
            alpha,
        )
        val hint = withAlpha(colors.hint, alpha)

        fill.color = withAlpha(
            when {
                accent -> colors.accent
                state.pressed -> colors.keyPressed
                else -> key.style.key
            },
            alpha,
        )
        val radius = layout.cornerRadius
        canvas.drawRoundRect(left, top, left + width, top + height, radius, radius, fill)
        if (state.modifierState == Protocol.STATE_ONE_SHOT) {
            stroke.color = withAlpha(colors.accent, alpha)
            stroke.strokeWidth = OUTLINE_WIDTH
            val inset = OUTLINE_WIDTH / 2
            canvas.drawRoundRect(
                left + inset, top + inset, left + width - inset, top + height - inset,
                radius - inset, radius - inset, stroke,
            )
        }

        if (steering) {
            for (i in STEERING_ICONS.indices) {
                drawIcon(canvas, STEERING_ICONS[i], centerX + (i - 1.5f) * STEERING_SPACING, centerY, foreground, hint)
            }
            return
        }

        val face = faceOf(state)
        if (face.icon != null) {
            drawIcon(canvas, face.icon, centerX, centerY, foreground, hint)
        } else {
            drawLabel(canvas, state, face, centerX, centerY, width, height, foreground)
        }
        if (face.flick != null) {
            val length = face.flick.length
            drawText(canvas, face.flick, left + width - 5f - length * 2.8f, top + 9.5f, if (length > 1) 9f else 12f, hint)
        }
        if (key.homing) {
            fill.color = hint
            val markerTop = top + height - 5f
            canvas.drawRoundRect(centerX - 5f, markerTop, centerX + 5f, markerTop + 1.6f, 0.8f, 0.8f, fill)
        }
    }

    private fun drawLabel(
        canvas: Canvas,
        state: KeyState,
        face: Face,
        centerX: Float,
        centerY: Float,
        width: Float,
        height: Float,
        color: Int,
    ) {
        val label = labelOf(state, face) ?: return
        val size = when {
            label.length == 1 -> if (height > 42f) 22f else 18f
            label.length > 4 -> 8.5f
            label.length == 4 && width < 40f -> 9.5f
            else -> 12.5f
        }
        val offset = if (face.flick != null || (face === state.key.base && state.isLetter)) 4f else 0f
        drawText(canvas, label, centerX, centerY + offset, size, color)
    }

    private fun drawText(canvas: Canvas, label: String, x: Float, centerY: Float, size: Float, color: Int) {
        text.color = color
        text.textSize = size
        canvas.drawText(label, x, centerY + size * 0.355f, text)
    }

    private fun drawIcon(canvas: Canvas, name: String, x: Float, y: Float, color: Int, hint: Int) {
        if (name == "space") {
            fill.color = hint
            for (i in -3..3) canvas.drawCircle(x + i * 9f, y, 1.4f, fill)
            return
        }
        if (name == "lace-code") return drawLaceCode(canvas, x, y, color ushr 24)
        val path = ICONS[name] ?: return
        stroke.color = color
        stroke.strokeWidth = if (name == "enter") 2f else 1.8f
        canvas.save()
        canvas.translate(x, y)
        canvas.drawPath(path, stroke)
        canvas.restore()
    }

    private fun drawLaceCode(canvas: Canvas, x: Float, y: Float, alpha: Int) {
        // One layer, so the overlapping shapes do not show through each other when dimmed.
        canvas.saveLayerAlpha(x - 14f, y - 14f, x + 14f, y + 14f, alpha)
        canvas.translate(x, y)
        canvas.scale(LACE_CODE_SCALE, LACE_CODE_SCALE)
        fill.color = LACE_CODE_BACKGROUND
        canvas.drawRoundRect(-36f, -36f, 36f, 36f, 17f, 17f, fill)
        stroke.strokeWidth = 6f
        stroke.color = LACE_CODE_PINK
        canvas.drawPath(LACE_CODE_BRACKETS, stroke)
        stroke.color = LACE_CODE_WHITE
        canvas.drawLine(0f, -12f, 0f, 12f, stroke)
        canvas.restore()
    }

    private fun withAlpha(color: Int, alpha: Int): Int = (color and 0xFFFFFF) or (alpha shl 24)

    private companion object {
        const val MAX_SCREEN_SHARE = 0.55f
        const val DIMMED_ALPHA = 71
        const val OUTLINE_WIDTH = 2f
        const val STEERING_SPACING = 30f
        val STEERING_ICONS = arrayOf("left", "up", "down", "right")

        /** Height of the hide and switch buttons Android draws below a keyboard. */
        const val SYSTEM_BUTTONS_DP = 48f
        const val BOTTOM_GAP_DP = 4f

        const val SUGGESTION_SLOTS = 3
        const val SUGGESTION_SIZE = 15f

        const val PREVIEW_HEIGHT = 50f
        const val PREVIEW_RADIUS = 14f
        const val PREVIEW_IN_MS = 80L
        const val PREVIEW_OUT_MS = 90L

        /** The Lace Code app icon is 72 units wide and drawn at 26 dp. */
        const val LACE_CODE_SCALE = 26f / 72f
        const val LACE_CODE_BACKGROUND = 0xFF1F1F1F.toInt()
        const val LACE_CODE_PINK = 0xFFF2A7B5.toInt()
        const val LACE_CODE_WHITE = 0xFFF5F0E8.toInt()
        val LACE_CODE_BRACKETS = icon(
            floatArrayOf(-10f, -14f, -24f, 0f, -10f, 14f),
            floatArrayOf(10f, -14f, 24f, 0f, 10f, 14f),
        )

        /** Each icon is a list of lines, centered on 0,0. */
        val ICONS = mapOf(
            "left" to icon(floatArrayOf(6f, 0f, -6f, 0f), floatArrayOf(-1.5f, -4.5f, -6f, 0f, -1.5f, 4.5f)),
            "right" to icon(floatArrayOf(-6f, 0f, 6f, 0f), floatArrayOf(1.5f, -4.5f, 6f, 0f, 1.5f, 4.5f)),
            "up" to icon(floatArrayOf(0f, 6f, 0f, -6f), floatArrayOf(-4.5f, -1.5f, 0f, -6f, 4.5f, -1.5f)),
            "down" to icon(floatArrayOf(0f, -6f, 0f, 6f), floatArrayOf(-4.5f, 1.5f, 0f, 6f, 4.5f, 1.5f)),
            "enter" to icon(floatArrayOf(9f, -7f, 9f, 2f, -9f, 2f), floatArrayOf(-4f, -3f, -9f, 2f, -4f, 7f)),
            "shift" to icon(
                floatArrayOf(0f, -9f, 9f, 0f, 4.5f, 0f, 4.5f, 7.5f, -4.5f, 7.5f, -4.5f, 0f, -9f, 0f, 0f, -9f),
            ),
            "backspace" to icon(
                floatArrayOf(-11f, 0f, -4f, -7.5f, 10f, -7.5f, 10f, 7.5f, -4f, 7.5f, -11f, 0f),
                floatArrayOf(0f, -3f, 6f, 3f),
                floatArrayOf(6f, -3f, 0f, 3f),
            ),
            "emoji" to icon(floatArrayOf(-3f, -3f, -3f, -2f), floatArrayOf(3f, -3f, 3f, -2f)).apply {
                addCircle(0f, 0f, 9f, Path.Direction.CW)
                moveTo(-4f, 2.5f)
                quadTo(0f, 6.5f, 4f, 2.5f)
            },
        )

        fun icon(vararg lines: FloatArray) = Path().apply {
            for (points in lines) {
                moveTo(points[0], points[1])
                for (i in 2 until points.size step 2) lineTo(points[i], points[i + 1])
            }
        }
    }
}

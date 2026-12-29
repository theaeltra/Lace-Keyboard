package io.github.theaeltra.lace

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Paint
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import android.widget.GridView
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.TextView

/**
 * Covers the keyboard while the user picks emoji. While searching, it shrinks to a strip above the
 * keys, which then type into the search instead of the app.
 */
@SuppressLint("ViewConstructor")
internal class EmojiPanel(
    context: Context,
    private val colors: KeyboardLayout.Colors,
    private val listener: Listener,
) : LinearLayout(context) {
    interface Listener {
        fun onEmoji(emoji: String)

        fun onEmojiBackspace()

        fun onEmojiClosed()

        fun onEmojiSearch()

        fun onEmojiSearchClosed()

        fun recentEmoji(): List<String>
    }

    private val density = resources.displayMetrics.density
    private val browser = LinearLayout(context)
    private val searcher = LinearLayout(context)
    private val queryView = button("", 16f)
    private val results = LinearLayout(context)
    private val resultScroll = HorizontalScrollView(context)
    private val noRecent = button(context.getString(R.string.emoji_no_recent), 14f)
    private val tabs = LinearLayout(context)
    private val grid = GridView(context)
    private val adapter = EmojiAdapter()

    /** One list per tab, read the first time the panel opens. */
    private var list: EmojiList? = null
    private var query = ""

    var searching = false
        private set

    init {
        orientation = VERTICAL
        // Touches between the buttons must not reach the keys below.
        isClickable = true
        isFocusable = false
        setBackgroundColor(colors.background)

        browser.orientation = VERTICAL
        addView(browser, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        browser.addView(tabs, LayoutParams(LayoutParams.MATCH_PARENT, dp(44)))
        grid.numColumns = GridView.AUTO_FIT
        grid.columnWidth = dp(CELL_DP)
        grid.stretchMode = GridView.STRETCH_COLUMN_WIDTH
        grid.adapter = adapter
        grid.setOnItemClickListener { _, _, position, _ -> listener.onEmoji(adapter.emoji[position]) }
        browser.addView(grid, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))

        grid.emptyView = noRecent
        browser.addView(noRecent, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))

        val bottom = LinearLayout(context)
        bottom.addView(button("ABC", 14f).apply {
            background = rounded(colors.key)
            setOnClickListener { listener.onEmojiClosed() }
        }, buttonParams(1.5f))
        bottom.addView(button(SEARCH_ICON + context.getString(R.string.emoji_search), 14f).apply {
            background = rounded(colors.key)
            setTextColor(colors.hint)
            setOnClickListener { listener.onEmojiSearch() }
        }, buttonParams(7f))
        bottom.addView(button("\u232B", 20f).apply {
            background = rounded(colors.key)
            contentDescription = context.getString(R.string.emoji_backspace)
            setOnClickListener { listener.onEmojiBackspace() }
            setOnLongClickListener { repeatBackspace(this) }
        }, buttonParams(1.5f))
        browser.addView(bottom, LayoutParams(LayoutParams.MATCH_PARENT, dp(48)))
        createSearcher()
    }

    private fun createSearcher() {
        searcher.orientation = VERTICAL
        searcher.visibility = View.GONE
        addView(searcher, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))

        val box = LinearLayout(context)
        queryView.gravity = Gravity.CENTER_VERTICAL
        queryView.setPadding(dp(12), 0, dp(12), 0)
        queryView.background = rounded(colors.key)
        queryView.maxLines = 1
        box.addView(queryView, buttonParams(8.5f))
        box.addView(button("\u2715", 16f).apply {
            background = rounded(colors.key)
            contentDescription = context.getString(R.string.emoji_search_close)
            setOnClickListener { listener.onEmojiSearchClosed() }
        }, buttonParams(1.5f))
        searcher.addView(box, LayoutParams(LayoutParams.MATCH_PARENT, dp(44)))
        resultScroll.isHorizontalScrollBarEnabled = false
        resultScroll.addView(results)
        searcher.addView(resultScroll, LayoutParams(LayoutParams.MATCH_PARENT, dp(CELL_DP)))
    }

    /** Takes the keyboard's exact size, so the app above does not resize. */
    fun open(height: Int, left: Int, right: Int, bottom: Int) {
        if (list == null) load()
        show(search = false, height, left, right, bottom)
        select(if (listener.recentEmoji().isEmpty()) 1 else 0)
    }

    /** Shows the search strip and returns its height. */
    fun openSearch(left: Int, right: Int): Int {
        val height = dp(44) + dp(CELL_DP)
        show(search = true, height, left, right, 0)
        updateQuery("")
        return height
    }

    fun close() {
        searching = false
        query = ""
        visibility = View.GONE
    }

    private fun show(search: Boolean, height: Int, left: Int, right: Int, bottom: Int) {
        searching = search
        query = ""
        browser.visibility = if (search) View.GONE else View.VISIBLE
        searcher.visibility = if (search) View.VISIBLE else View.GONE
        setPadding(left, 0, right, bottom)
        layoutParams = layoutParams.also { it.height = height }
        visibility = View.VISIBLE
    }

    fun type(codePoint: Int) {
        if (query.length < MAX_QUERY) updateQuery(query + String(Character.toChars(codePoint)))
    }

    fun deleteLast() = updateQuery(query.dropLast(1))

    fun pickFirst() {
        (results.getChildAt(0) as? TextView)?.let { listener.onEmoji(it.text.toString()) }
    }

    private fun updateQuery(value: String) {
        query = value
        queryView.text = if (value.isEmpty()) SEARCH_ICON + context.getString(R.string.emoji_search) else value + "\u258F"
        queryView.setTextColor(if (value.isEmpty()) colors.hint else colors.label)
        results.removeAllViews()
        resultScroll.scrollTo(0, 0)
        val found = if (value.isBlank()) listener.recentEmoji() else list?.search(value).orEmpty()
        for (emoji in found) {
            val view = button(emoji, 26f)
            view.setOnClickListener { listener.onEmoji(emoji) }
            results.addView(view, LayoutParams(dp(CELL_DP), dp(CELL_DP)))
        }
        if (found.isEmpty() && value.isNotBlank()) {
            // Not a TextView directly, so that Enter cannot pick the message.
            val message = LinearLayout(context)
            message.addView(button(context.getString(R.string.emoji_no_results), 14f))
            message.gravity = Gravity.CENTER_VERTICAL
            message.setPadding(dp(12), 0, dp(12), 0)
            results.addView(message, LayoutParams(LayoutParams.WRAP_CONTENT, dp(CELL_DP)))
        }
    }

    private fun load() {
        val paint = Paint()
        // Older Android versions cannot draw the newest emoji.
        val loaded = context.assets.open("emoji.txt").bufferedReader().useLines { EmojiList.parse(it, paint::hasGlyph) }
        list = loaded
        val labels = listOf(RECENT_ICON) + loaded.categories.map { it.first().emoji }
        labels.forEachIndexed { index, label ->
            val tab = button(label, 18f)
            if (index == 0) tab.contentDescription = context.getString(R.string.emoji_recent)
            tab.setOnClickListener { select(index) }
            tabs.addView(tab, buttonParams(1f))
        }
    }

    /** Tab 0 holds the recent emoji. */
    private fun select(index: Int) {
        for (i in 0 until tabs.childCount) {
            tabs.getChildAt(i).background = if (i == index) rounded(colors.keyPressed) else null
        }
        adapter.emoji =
            if (index == 0) listener.recentEmoji() else list?.categories?.getOrNull(index - 1).orEmpty().map { it.emoji }
        adapter.notifyDataSetChanged()
        grid.setSelection(0)
    }

    private fun repeatBackspace(button: View): Boolean {
        button.post(object : Runnable {
            override fun run() {
                if (!button.isPressed || !button.isShown) return
                listener.onEmojiBackspace()
                button.postDelayed(this, REPEAT_MS)
            }
        })
        return true
    }

    private fun button(label: String, sizeDp: Float) = TextView(context).apply {
        text = label
        gravity = Gravity.CENTER
        setTextColor(colors.label)
        // In dp like the keys, because the panel cannot grow with the font size.
        setTextSize(TypedValue.COMPLEX_UNIT_DIP, sizeDp)
    }

    private fun buttonParams(weight: Float) = LayoutParams(0, LayoutParams.MATCH_PARENT, weight).apply {
        setMargins(dp(2), dp(3), dp(2), dp(3))
    }

    private fun rounded(color: Int) = GradientDrawable().apply {
        setColor(color)
        cornerRadius = 8 * density
    }

    private fun dp(value: Int) = (value * density).toInt()

    private inner class EmojiAdapter : BaseAdapter() {
        var emoji = emptyList<String>()

        override fun getCount() = emoji.size

        override fun getItem(position: Int) = emoji[position]

        override fun getItemId(position: Int) = position.toLong()

        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
            val view = convertView as? TextView ?: button("", 26f).apply { minimumHeight = dp(CELL_DP) }
            view.text = emoji[position]
            return view
        }
    }

    private companion object {
        const val CELL_DP = 44
        const val REPEAT_MS = 60L
        const val MAX_QUERY = 40
        const val SEARCH_ICON = "\uD83D\uDD0D  "
        const val RECENT_ICON = "\uD83D\uDD58"
    }
}

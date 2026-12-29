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
import android.widget.LinearLayout
import android.widget.TextView

/** Covers the keyboard while the user picks emoji. Picks are not remembered. */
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
    }

    private val density = resources.displayMetrics.density
    private val tabs = LinearLayout(context)
    private val grid = GridView(context)
    private val adapter = EmojiAdapter()

    /** One list per tab, read the first time the panel opens. */
    private var categories = emptyList<List<String>>()

    init {
        orientation = VERTICAL
        // Touches between the buttons must not reach the keys below.
        isClickable = true
        isFocusable = false
        setBackgroundColor(colors.background)

        addView(tabs, LayoutParams(LayoutParams.MATCH_PARENT, dp(44)))
        grid.numColumns = GridView.AUTO_FIT
        grid.columnWidth = dp(CELL_DP)
        grid.stretchMode = GridView.STRETCH_COLUMN_WIDTH
        grid.adapter = adapter
        grid.setOnItemClickListener { _, _, position, _ -> listener.onEmoji(adapter.emoji[position]) }
        addView(grid, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))

        val bottom = LinearLayout(context)
        bottom.addView(button("ABC", 14f).apply {
            background = rounded(colors.key)
            setOnClickListener { listener.onEmojiClosed() }
        }, buttonParams(1.5f))
        bottom.addView(View(context), LayoutParams(0, 1, 7f))
        bottom.addView(button("\u232B", 20f).apply {
            background = rounded(colors.key)
            contentDescription = context.getString(R.string.emoji_backspace)
            setOnClickListener { listener.onEmojiBackspace() }
            setOnLongClickListener { repeatBackspace(this) }
        }, buttonParams(1.5f))
        addView(bottom, LayoutParams(LayoutParams.MATCH_PARENT, dp(48)))
    }

    /** Takes the keyboard's exact size, so the app above does not resize. */
    fun open(height: Int, left: Int, right: Int, bottom: Int) {
        if (categories.isEmpty()) load()
        setPadding(left, 0, right, bottom)
        layoutParams = layoutParams.also { it.height = height }
        visibility = View.VISIBLE
    }

    private fun load() {
        val paint = Paint()
        categories = context.assets.open("emoji.txt").bufferedReader().useLines { lines ->
            // Older Android versions cannot draw the newest emoji.
            lines.map { line -> line.split(' ').filter(paint::hasGlyph) }.filter { it.isNotEmpty() }.toList()
        }
        categories.forEachIndexed { index, emoji ->
            val tab = button(emoji.first(), 18f)
            tab.setOnClickListener { select(index) }
            tabs.addView(tab, buttonParams(1f))
        }
        if (categories.isNotEmpty()) select(0)
    }

    private fun select(index: Int) {
        for (i in 0 until tabs.childCount) {
            tabs.getChildAt(i).background = if (i == index) rounded(colors.keyPressed) else null
        }
        adapter.emoji = categories[index]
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
    }
}

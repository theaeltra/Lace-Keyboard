package io.github.theaeltra.lace

import org.json.JSONObject

/** `design/layout.json`, read for drawing only. The engine decides which key is touched. */
internal class KeyboardLayout(
    val columns: Float,
    val gapX: Float,
    val gapY: Float,
    val cornerRadius: Float,
    /** Total height of the rows, without the suggestion bar. */
    val heightDp: Float,
    val suggestionBarDp: Float,
    val colors: Colors,
    /** Row by row, matching the key indices used by the engine. */
    val keys: List<Key>,
) {
    class Colors(
        val background: Int,
        val key: Int,
        val keyPressed: Int,
        val accent: Int,
        val onAccent: Int,
        val label: Int,
        val hint: Int,
    )

    /** Colors of a key and its label. */
    class Style(val key: Int, val label: Int)

    class Face(val label: String?, val icon: String?, val flick: String?)

    /** [x] and [width] are in columns, [y] and [height] in dp. All include the gap. */
    class Key(
        val id: String,
        val x: Float,
        val y: Float,
        val width: Float,
        val height: Float,
        val base: Face,
        val symbols: Face?,
        val style: Style,
        val homing: Boolean,
        val trackpad: Boolean,
    )

    companion object {
        fun parse(json: String): KeyboardLayout {
            val root = JSONObject(json)
            val colors = colors(root.getJSONObject("colors"))
            val plain = Style(colors.key, colors.label)
            val styles = root.getJSONObject("styles")
            val gap = root.getJSONObject("keyGapDp")
            val keys = mutableListOf<Key>()
            val rows = root.getJSONArray("rows")
            var y = 0f
            for (r in 0 until rows.length()) {
                val row = rows.getJSONObject(r)
                val height = row.getDouble("heightDp").toFloat()
                var x = row.optDouble("insetColumns", 0.0).toFloat()
                val rowKeys = row.getJSONArray("keys")
                for (k in 0 until rowKeys.length()) {
                    val key = rowKeys.getJSONObject(k)
                    val width = key.getDouble("w").toFloat()
                    keys += Key(
                        id = key.getString("id"),
                        x = x,
                        y = y,
                        width = width,
                        height = height,
                        base = face(key),
                        symbols = key.optJSONObject("sym")?.let(::face),
                        style = key.text("style")?.let { style(styles.getJSONObject(it)) } ?: plain,
                        homing = key.optBoolean("homing"),
                        trackpad = key.text("role") == "trackpad",
                    )
                    x += width
                }
                y += height
            }
            return KeyboardLayout(
                columns = root.getDouble("columns").toFloat(),
                gapX = gap.getDouble("horizontal").toFloat(),
                gapY = gap.getDouble("vertical").toFloat(),
                cornerRadius = root.getDouble("cornerRadiusDp").toFloat(),
                heightDp = y,
                suggestionBarDp = root.getDouble("suggestionBarDp").toFloat(),
                colors = colors,
                keys = keys,
            )
        }

        private fun face(json: JSONObject) = Face(json.text("label"), json.text("icon"), json.text("flick"))

        private fun colors(json: JSONObject) = Colors(
            background = json.color("background"),
            key = json.color("key"),
            keyPressed = json.color("keyPressed"),
            accent = json.color("accent"),
            onAccent = json.color("onAccent"),
            label = json.color("label"),
            hint = json.color("hint"),
        )

        private fun style(json: JSONObject) = Style(json.color("key"), json.color("label"))

        private fun JSONObject.color(name: String): Int =
            0xFF000000.toInt() or getString(name).removePrefix("#").toInt(16)

        private fun JSONObject.text(name: String): String? = if (has(name)) getString(name) else null
    }
}

package io.github.theaeltra.lace

/** The bundled emoji with their English and Indonesian search words. */
internal class EmojiList(val categories: List<List<Entry>>) {
    class Entry(val emoji: String, val name: List<String>, val keywords: List<String>)

    /** Every word of [query] must start a search word. Whole words and names come first. */
    fun search(query: String): List<String> {
        val words = query.lowercase().split(' ').filter { it.isNotEmpty() }
        if (words.isEmpty()) return emptyList()
        return categories.flatten()
            .mapNotNull { entry -> score(entry, words)?.let { entry.emoji to it } }
            .sortedBy { it.second }
            .take(MAX_RESULTS)
            .map { it.first }
    }

    private fun score(entry: Entry, words: List<String>): Int? = words.sumOf { word ->
        when {
            word in entry.name -> 0
            word in entry.keywords -> 1
            entry.name.any { it.startsWith(word) } -> 2
            entry.keywords.any { it.startsWith(word) } -> 3
            else -> return null
        }.toInt()
    }

    companion object {
        private const val MAX_RESULTS = 40
        private const val MAX_RECENT = 40

        /** One emoji per line as `emoji, name, keywords` with tabs, and a blank line between categories. */
        fun parse(lines: Sequence<String>, canDraw: (String) -> Boolean): EmojiList {
            val categories = mutableListOf(mutableListOf<Entry>())
            for (line in lines) {
                if (line.isEmpty()) {
                    categories.add(mutableListOf())
                    continue
                }
                val (emoji, name, keywords) = line.split('\t')
                if (canDraw(emoji)) categories.last().add(Entry(emoji, name.split(' '), keywords.split(' ')))
            }
            return EmojiList(categories.filter { it.isNotEmpty() })
        }

        fun addRecent(recent: List<String>, emoji: String): List<String> =
            (listOf(emoji) + (recent - emoji)).take(MAX_RECENT)
    }
}

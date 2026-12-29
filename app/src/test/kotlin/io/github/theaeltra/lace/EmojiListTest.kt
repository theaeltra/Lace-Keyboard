package io.github.theaeltra.lace

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class EmojiListTest {
    private val list = File("src/main/assets/emoji.txt").useLines { lines -> EmojiList.parse(lines) { true } }

    @Test
    fun readsEveryCategory() {
        assertEquals(9, list.categories.size)
        assertTrue(list.categories.all { it.size > 50 })
    }

    @Test
    fun findsEmojiInBothLanguages() {
        assertTrue("\uD83D\uDC31" in list.search("cat"))
        assertTrue("\uD83D\uDC31" in list.search("kucing"))
        assertTrue("\uD83D\uDD25" in list.search("API"))
        assertTrue("\uD83D\uDD25" in list.search("fir"))
    }

    @Test
    fun everyWordMustMatch() {
        val both = list.search("red heart")
        assertEquals("\u2764\uFE0F", both.first())
        assertTrue(list.search("red zzzz").isEmpty())
        assertTrue(list.search(" ").isEmpty())
    }

    @Test
    fun recentEmojiMoveToTheFrontWithoutRepeating() {
        assertEquals(listOf("b", "a", "c"), EmojiList.addRecent(listOf("a", "b", "c"), "b"))
        assertEquals(40, EmojiList.addRecent(List(40) { "$it" }, "new").size)
    }
}

package io.github.theaeltra.lace

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class KeyboardLayoutTest {
    private val layout = KeyboardLayout.parse(File("../design/layout.json").readText())

    @Test
    fun readsTheRealLayout() {
        assertEquals(302f, layout.heightDp, 0f)
        assertEquals(38f, layout.suggestionBarDp, 0f)
        assertEquals(0xFF17141A.toInt(), layout.colors.background)
        assertEquals("esc", layout.keys.first().id)
        assertEquals("enter", layout.keys.last().id)
        assertEquals(1, layout.keys.count { it.trackpad })
        assertTrue(layout.keys.map { it.id }.containsAll(listOf("ctrl", "alt", "shift")))
    }

    @Test
    fun importantKeysHaveTheirOwnColors() {
        val styles = layout.keys.associate { it.id to it.style }
        assertEquals(layout.colors.key, styles.getValue("a").key)
        assertEquals(layout.colors.accent, styles.getValue("enter").key)
        assertEquals(styles.getValue("esc").key, styles.getValue("backspace").key)
        val distinct = listOf("a", "ctrl", "esc", "left", "enter").map { styles.getValue(it).key }.toSet()
        assertEquals(5, distinct.size)
    }

    @Test
    fun everyFaceHasSomethingToDraw() {
        for (key in layout.keys) {
            for (face in listOfNotNull(key.base, key.symbols)) {
                assertTrue(key.id, face.label != null || face.icon != null)
            }
            assertTrue(key.id, key.x >= 0 && key.x + key.width <= layout.columns + 0.001f)
        }
    }
}

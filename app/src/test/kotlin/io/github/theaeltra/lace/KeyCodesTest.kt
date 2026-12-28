package io.github.theaeltra.lace

import android.view.KeyEvent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class KeyCodesTest {
    @Test
    fun everyPrintableAsciiCharacterHasItsOwnKey() {
        val found = (' '.code..'~'.code).map { char ->
            KeyCodes.find(char).also { assertNotEquals("'${char.toChar()}'", KeyCodes.NONE, it) }
        }
        assertEquals(found.size, found.toSet().size)
    }

    @Test
    fun symbolsUseTheUsLayout() {
        assertEquals(KeyEvent.KEYCODE_MINUS or KeyCodes.SHIFT, KeyCodes.find('_'.code))
        assertEquals(KeyEvent.KEYCODE_2 or KeyCodes.SHIFT, KeyCodes.find('@'.code))
        assertEquals(KeyEvent.KEYCODE_0 or KeyCodes.SHIFT, KeyCodes.find(')'.code))
        assertEquals(KeyEvent.KEYCODE_BACKSLASH, KeyCodes.find('\\'.code))
        assertEquals(KeyEvent.KEYCODE_C, KeyCodes.find('c'.code))
    }

    @Test
    fun otherCharactersHaveNoKey() {
        assertEquals(KeyCodes.NONE, KeyCodes.find('é'.code))
        assertEquals(KeyCodes.NONE, KeyCodes.find('\n'.code))
        assertEquals(KeyCodes.NONE, KeyCodes.find(-1))
    }
}

package io.github.theaeltra.lace

import android.view.KeyEvent

/** Finds the US keyboard key for a character, for use with Ctrl or Alt. */
internal object KeyCodes {
    const val NONE = 0

    /** Set in the result when the character also needs Shift. */
    const val SHIFT = 1 shl 16

    private val codes = IntArray(128).apply {
        for (i in 0 until 26) {
            this['a'.code + i] = KeyEvent.KEYCODE_A + i
            this['A'.code + i] = (KeyEvent.KEYCODE_A + i) or SHIFT
        }
        for (i in 0..9) this['0'.code + i] = KeyEvent.KEYCODE_0 + i
        ")!@#$%^&*(".forEachIndexed { i, c -> this[c.code] = (KeyEvent.KEYCODE_0 + i) or SHIFT }
        this[' '.code] = KeyEvent.KEYCODE_SPACE
        pair('`', '~', KeyEvent.KEYCODE_GRAVE)
        pair('-', '_', KeyEvent.KEYCODE_MINUS)
        pair('=', '+', KeyEvent.KEYCODE_EQUALS)
        pair('[', '{', KeyEvent.KEYCODE_LEFT_BRACKET)
        pair(']', '}', KeyEvent.KEYCODE_RIGHT_BRACKET)
        pair('\\', '|', KeyEvent.KEYCODE_BACKSLASH)
        pair(';', ':', KeyEvent.KEYCODE_SEMICOLON)
        pair('\'', '"', KeyEvent.KEYCODE_APOSTROPHE)
        pair(',', '<', KeyEvent.KEYCODE_COMMA)
        pair('.', '>', KeyEvent.KEYCODE_PERIOD)
        pair('/', '?', KeyEvent.KEYCODE_SLASH)
    }

    private fun IntArray.pair(plain: Char, shifted: Char, code: Int) {
        this[plain.code] = code
        this[shifted.code] = code or SHIFT
    }

    /** Key code for [char], with [SHIFT] if needed, or [NONE] if no key types it. */
    fun find(char: Int): Int = if (char in codes.indices) codes[char] else NONE
}

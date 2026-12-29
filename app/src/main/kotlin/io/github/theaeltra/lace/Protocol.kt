package io.github.theaeltra.lace

/** Integers shared with `crates/lace-jni/src/protocol.rs`; a Rust test compares them. */
internal object Protocol {
    const val TEXT = 0
    const val CHAR_KEY = 1
    const val NAMED_KEY = 2
    const val PASTE = 3
    const val PRESS = 4
    const val RELEASE = 5
    const val LAYER = 6
    const val MODIFIER = 7
    const val CURSOR_MODE = 8
    const val HAPTIC = 9
    const val FLICK = 10
    const val EMOJI = 11

    const val KEY_ESCAPE = 0
    const val KEY_TAB = 1
    const val KEY_ENTER = 2
    const val KEY_BACKSPACE = 3
    const val KEY_FORWARD_DELETE = 4
    const val KEY_LEFT = 5
    const val KEY_DOWN = 6
    const val KEY_UP = 7
    const val KEY_RIGHT = 8
    const val KEY_HOME = 9
    const val KEY_END = 10
    const val KEY_PAGE_UP = 11
    const val KEY_PAGE_DOWN = 12
    /** F1 is 101, F12 is 112. */
    const val KEY_FUNCTION = 100

    const val LAYER_BASE = 0
    const val LAYER_SYMBOLS = 1

    const val STATE_OFF = 0
    const val STATE_ONE_SHOT = 1
    const val STATE_LOCKED = 2

    const val HAPTIC_KEY_PRESS = 0
    const val HAPTIC_CURSOR_START = 1

    const val PHASE_DOWN = 0
    const val PHASE_MOVE = 1
    const val PHASE_UP = 2
    const val PHASE_CANCEL = 3

    const val NO_DEADLINE = -1L

    const val MOD_CTRL = 1
    const val MOD_ALT = 2
    const val MOD_SHIFT = 4
}

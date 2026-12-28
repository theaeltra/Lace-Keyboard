package io.github.theaeltra.lace

/**
 * The Rust engine, bound in `crates/lace-jni/src/lib.rs`. Call it only from the
 * main thread. Errors arrive as [RuntimeException].
 */
internal object NativeEngine {
    init {
        System.loadLibrary("lace_jni")
    }

    external fun create(layoutJson: String): Long
    external fun destroy(handle: Long)
    external fun resize(handle: Long, widthDp: Float)
    external fun touch(handle: Long, phase: Int, pointer: Int, x: Float, y: Float, timeMs: Long): IntArray?
    external fun tick(handle: Long, nowMs: Long): IntArray?
    external fun nextDeadline(handle: Long): Long
    external fun reset(handle: Long): IntArray?

    /** The word being typed, then its suggestions, one per line. */
    external fun suggestions(handle: Long): String
    external fun accept(handle: Long, index: Int): IntArray?
    external fun forgetWord(handle: Long)
}

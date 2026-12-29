package io.github.theaeltra.lace

import android.content.Context
import android.content.SharedPreferences

/** The user's settings and recent emoji. Typed text is never written here. */
internal object Preferences {
    const val SUGGESTIONS = "suggestions"
    const val RECENT_EMOJI = "recent_emoji"

    fun open(context: Context): SharedPreferences =
        context.getSharedPreferences("settings", Context.MODE_PRIVATE)
}

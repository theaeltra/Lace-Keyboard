package io.github.theaeltra.lace

import android.content.Context
import android.content.SharedPreferences

/** The user's settings. Nothing typed is ever written here. */
internal object Preferences {
    const val SUGGESTIONS = "suggestions"

    fun open(context: Context): SharedPreferences =
        context.getSharedPreferences("settings", Context.MODE_PRIVATE)
}

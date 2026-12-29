package io.github.theaeltra.lace

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.Switch

class SetupActivity : Activity() {
    private val inputMethods by lazy { getSystemService(InputMethodManager::class.java) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.setup)
        findViewById<Button>(R.id.enable).setOnClickListener {
            startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
        }
        findViewById<Button>(R.id.choose).setOnClickListener { inputMethods.showInputMethodPicker() }
        val preferences = Preferences.open(this)
        findViewById<Switch>(R.id.suggestions).apply {
            isChecked = preferences.getBoolean(Preferences.SUGGESTIONS, true)
            setOnCheckedChangeListener { _, checked ->
                preferences.edit().putBoolean(Preferences.SUGGESTIONS, checked).apply()
            }
        }
    }

    override fun onResume() {
        super.onResume()
        findViewById<Button>(R.id.choose).isEnabled =
            inputMethods.enabledInputMethodList.any { it.packageName == packageName }
    }
}

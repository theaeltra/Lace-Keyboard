---
name: lace-android-ime
description: Use when working on the Kotlin side of Lace Keyboard or its JNI bridge, including InputMethodService, the manifest, sending text and keys to Termux, Ctrl/Alt combinations, insets, clipboard paste, and native library loading.
---

# Lace Android IME

Kotlin handles only what Android requires: the service lifecycle, drawing, haptics, timers, and `InputConnection`. Typing decisions belong in `lace-core`; see the `lace-input-engine` skill.

- Application ID: `io.github.theaeltra.lace`; the name shown on the phone is LaceKey
- `minSdk` 26, `compileSdk` and `targetSdk` 36
- ABI: `arm64-v8a`

## Manifest

```xml
<service
    android:name=".LaceInputMethodService"
    android:exported="true"
    android:label="@string/app_name"
    android:permission="android.permission.BIND_INPUT_METHOD">
    <intent-filter>
        <action android:name="android.view.InputMethod" />
    </intent-filter>
    <meta-data
        android:name="android.view.im"
        android:resource="@xml/method" />
</service>
```

- `res/xml/method.xml` contains the `<input-method>` element.
- Include a launcher activity with buttons to enable the keyboard and to select it. A new IME is otherwise hard to find.
- Never request `INTERNET`.

## Service behavior

- Return `false` from `onEvaluateFullscreenMode`, or landscape typing covers the terminal.
- Reset the engine in `onFinishInput`, `onFinishInputView`, and `onStartInput`, but not when `restarting` is true. Apps can restart input in the same field between two fast key presses, and a reset would drop touches.
- Create a new engine in `onCreateInputView`. Rotation recreates the view without calling `onFinishInput`, and `reset` keeps the layer and locked modifiers, which the new view would not show.
- Pad the bottom of the view using system bar insets, not only navigation bars. Android draws its own hide and switch buttons below the keyboard, and reports them as a caption bar. Keep at least 48 dp plus a small gap whenever there is an inset.
- Show suggestions in terminals and in fields that are not passwords and do not set `TYPE_TEXT_FLAG_NO_SUGGESTIONS`. In normal fields, check the text before the cursor after `onUpdateSelection` and before accepting, and call `forgetWord` if the cursor left the word.
- Get `currentInputConnection` for each action. Do not cache it, and handle `null`.
- Forward every pointer in `ACTION_MOVE`. On `ACTION_CANCEL`, cancel all of them.
- Use `performHapticFeedback` rather than requesting `VIBRATE`.

## How Termux receives input

Verified against `TerminalView.java` and `KeyHandler.java` on the `termux-app` master branch in December 2026.

- Termux normally reports `TYPE_NULL`. With its character-based input option, it reports `TYPE_TEXT_VARIATION_VISIBLE_PASSWORD | TYPE_TEXT_FLAG_NO_SUGGESTIONS` without a class. Detect both with:

  ```kotlin
  val isTerminal = (info.inputType and InputType.TYPE_MASK_CLASS) == 0
  ```

- `commitText` goes straight to the terminal. It cannot carry `Ctrl` or `Alt` from this keyboard.
- `KeyEvent` meta state is respected for `Ctrl`, `Alt`, and `Shift`.
- Termux reads `META_ALT_LEFT_ON` as terminal Alt. Right Alt is used to compose characters instead.
- There is no document to query. Never rely on `getTextBeforeCursor`, `setSelection`, or composing text in a terminal.

| Action | Send |
| --- | --- |
| Text without `Ctrl` or `Alt` | `commitText(text, 1)`, already uppercased if `Shift` is active |
| Character with `Ctrl` or `Alt` | Key event for that character plus meta state |
| Esc, Tab, Enter, Backspace, Delete | Key event |
| Arrows, Home, End, PgUp, PgDn, F1-F12 | Key event |
| Paste | Clipboard text through `commitText` |

Use `KEYCODE_DEL` for Backspace and `KEYCODE_FORWARD_DEL` for Delete. Confusing them is a common mistake.

```kotlin
private fun sendKey(code: Int, meta: Int) {
    val ic = currentInputConnection ?: return
    val now = SystemClock.uptimeMillis()
    for (action in intArrayOf(KeyEvent.ACTION_DOWN, KeyEvent.ACTION_UP)) {
        ic.sendKeyEvent(
            KeyEvent(
                now, now, action, code, 0, meta,
                KeyCharacterMap.VIRTUAL_KEYBOARD, 0,
                KeyEvent.FLAG_SOFT_KEYBOARD or KeyEvent.FLAG_KEEP_TOUCH_MODE,
                InputDevice.SOURCE_KEYBOARD,
            ),
        )
    }
}
```

Set the general and left-side meta flags together:

| Modifier | Flags |
| --- | --- |
| Ctrl | `META_CTRL_ON or META_CTRL_LEFT_ON` |
| Alt | `META_ALT_ON or META_ALT_LEFT_ON` |
| Shift | `META_SHIFT_ON or META_SHIFT_LEFT_ON` |

For symbols with `Ctrl` or `Alt`, map each character to its US key code and add `Shift` where the symbol needs it. For example, `_` is `KEYCODE_MINUS` with `Shift`. Cover all 32 symbols in a table.

## Cursor control

Send each step as a D-pad key event with the active modifiers. This works in Termux and in normal text fields.

The program decides what up and down mean. Editors move between lines; shells normally show history. Do not try to detect which program is running.

In normal text fields, an arrow key at the end of the text can move focus to another view. Before sending left or right without a selection, check that there is text on that side. For up and down, make the same check only during cursor control. Skip these checks in terminals.

In a normal text field, plain Enter runs the field's action, such as Search or Send, unless `IME_FLAG_NO_ENTER_ACTION` is set.

## Paste and privacy

- Read the clipboard only in response to `PASTE`.
- Preserve pasted text exactly. If it contains a newline and the target is a terminal, ask for confirmation in the keyboard first, since the shell may run it.
- Never log text, key names, coordinates, or clipboard content in release builds. Coordinates alone can reveal what was typed.

## JNI boundary

`lace-jni` is a `cdylib` built with `jni` 0.22. Older examples using `JNIEnv` do not match this version. Check its current documentation before writing bindings; `native_method!` checks signatures and turns errors and panics into a `RuntimeException`.

```kotlin
internal object NativeEngine {
    init { System.loadLibrary("lace_jni") }

    external fun create(layoutJson: String): Long
    external fun destroy(handle: Long)
    external fun resize(handle: Long, widthDp: Float)
    external fun touch(handle: Long, phase: Int, pointer: Int, x: Float, y: Float, timeMs: Long): IntArray?
    external fun tick(handle: Long, nowMs: Long): IntArray?
    external fun nextDeadline(handle: Long): Long
    external fun reset(handle: Long): IntArray?
    external fun suggestions(handle: Long): String
    external fun accept(handle: Long, index: Int): IntArray?
    external fun forgetWord(handle: Long)
}
```

- Pass primitives. Never call back into Java for each key.
- Encode each action as three integers: `kind`, `value`, `modifiers`. Text is a Unicode code point. Return `null` when there is nothing to do.
- Define the integer constants once in Rust and once in Kotlin, in `protocol.rs` and `Protocol.kt`. A Rust test compares them.
- The handle is a boxed `Engine` pointer. Use it only on the main thread, set it to `0` after `destroy`, and treat `0` as an error.
- Rust panics must not cross JNI.
- Use `SystemClock.uptimeMillis()` for `tick`; it matches `MotionEvent.eventTime`.
- Bundle `design/layout.json` as an asset at build time instead of keeping a copy.

## Manual test on the phone

Hide Termux's own extra keys with Volume Up + K, then check:

1. `cat -v` shows the expected output for `Esc`, arrows, and `Alt` + letter.
2. `Ctrl+C` stops `sleep 100`; `Ctrl+D` closes `cat`; `Ctrl+R` opens history search.
3. `Shift+Tab` works in a program that uses it.
4. All 32 symbols type correctly on both layers.
5. In Neovim, sliding on the space bar moves in all four directions.
6. In a normal text field, typing, Backspace, and cursor control work.
7. Rotating the screen and switching apps leaves no stuck key or modifier.
8. The last row stays clear of the system's hide and switch buttons.
9. Tapping a suggestion adds only the rest of the word and a space. Password fields show no suggestions or previews.
10. Holding the space bar and `Shift` while sliding selects text in a normal text field.

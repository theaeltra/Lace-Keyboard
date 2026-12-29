# Lace Keyboard specification

This document defines what Lace must do. For how it is built, see [ARCHITECTURE.md](ARCHITECTURE.md).

**Status:** draft. The typing, modifier, cursor, and suggestion rules are implemented and tested in `lace-core`. The app implements the rest. The phone checklist has not been completed.

## Goal

A keyboard for writing code and running commands in Termux on an Android phone, with fewer typos than a general-purpose keyboard.

When requirements compete, prefer them in this order:

1. Typing accuracy
2. Access to terminal keys and symbols
3. Appearance

### Out of scope

- Autocorrect, learning words from the user, and swipe typing
- Stickers and GIFs
- Voice input
- Cloud sync, accounts, and analytics
- Layouts other than QWERTY, for the first version

## Target

| Item | Value |
| --- | --- |
| Main app | Termux |
| Other apps | Normal text fields must also work |
| Android | 8.0 (API 26) or later |
| CPU | `arm64-v8a` |
| Reference screen | 360 dp wide, portrait |

## Requirements

Use these IDs in tests, issues, and commits.

### Layout

| ID | Requirement |
| --- | --- |
| LAY-1 | Keys, sizes, and symbols match [`design/layout.json`](../design/layout.json). |
| LAY-2 | `Esc`, `Tab`, `Ctrl`, `Alt`, arrows, and digits are visible on the base layer. |
| LAY-3 | All 32 ASCII symbols can be typed from both layers. |
| LAY-4 | A symbol flicked from a key on the base layer is on that same key on the symbol layer. |
| LAY-5 | The Lace Code key switches to the symbol layer, which stays open until `ABC` is tapped. |
| LAY-6 | No key is covered by or touching the system navigation area, including the keyboard buttons Android draws there. |
| LAY-7 | Modifiers, arrows, `Esc` and `Backspace`, and `Enter` each have their own color. |

### Typing

| ID | Requirement |
| --- | --- |
| TYP-1 | Every touch on the key area selects a key. There are no dead zones. |
| TYP-2 | The key is chosen on touch-down and does not change if the finger drifts. |
| TYP-3 | When key presses overlap, characters appear in touch-down order and none are lost. |
| TYP-4 | Flicking up types the key's corner symbol. On a key without one, it counts as a tap. |
| TYP-5 | Holding `Backspace` or an arrow key repeats it. |
| TYP-6 | Lace never changes or replaces what was typed, and adds to it only when the user taps a suggestion. |
| TYP-7 | The pressed state appears on the first frame after touch-down. |
| TYP-8 | Pressing a character key shows its character in a bubble above the finger. Flicking changes the bubble to the corner symbol before release. Password fields show no bubble. |

### Modifiers

| ID | Requirement |
| --- | --- |
| MOD-1 | Tapping `Ctrl`, `Alt`, or `Shift` applies it to the next key only. |
| MOD-2 | Double-tapping locks the modifier. Tapping it again unlocks it. |
| MOD-3 | Holding a modifier while pressing another key applies it to that key. |
| MOD-4 | Modifiers can be combined, such as `Ctrl` + `Alt` + a letter. |
| MOD-5 | Off, active for one key, and locked look different without relying on color alone. |
| MOD-6 | `Shift` capitalizes letters and is sent with special keys, such as `Shift` + `Tab`. It does not change digits or symbols typed as text. |

### Space bar cursor control

| ID | Requirement |
| --- | --- |
| CUR-1 | A quick tap on the space bar types one space. |
| CUR-2 | Holding the space bar starts cursor control, with a vibration and a visible change. |
| CUR-3 | Sliding left or right moves one character per step. |
| CUR-4 | Sliding up or down moves one line per step. |
| CUR-5 | The number of steps depends on distance, not speed. |
| CUR-6 | A mostly horizontal slide does not change lines, and a mostly vertical slide does not move sideways. |
| CUR-7 | Holding near a keyboard edge keeps moving in that direction. |
| CUR-8 | Active modifiers apply to every step of the gesture. |
| CUR-9 | Releasing after cursor control types nothing, even if the finger did not move. |
| CUR-10 | `Ctrl`, `Alt`, and `Shift` can be pressed during the gesture. Holding `Shift` selects text while it is held; tapping it selects until the gesture ends. Neither leaves `Shift` on afterwards. |

Movement is sent as arrow keys, so the running program decides the result. In Vim, Neovim, and nano, up and down move between lines. At a shell prompt, they normally browse command history. This is expected behavior.

The same applies to selection: Lace sends `Shift` + arrow. Normal text fields select text with it. A plain shell prompt has no such selection, and Vim and Neovim need `:set keymodel=startsel,stopsel`.

### Suggestions

| ID | Requirement |
| --- | --- |
| SUG-1 | A bar above the keys shows up to three words that continue the word being typed. |
| SUG-2 | Tapping a suggestion types the rest of the word and a space. It never deletes anything. |
| SUG-3 | Suggestions come from word lists built into the app: commands, code, English, and Indonesian. Lace does not learn new words. |
| SUG-4 | If Lace cannot tell what is before the cursor, it shows nothing until the next word starts. |
| SUG-5 | The bar stays empty in password fields and in fields that ask for no suggestions. Terminals always get suggestions, because they do not say what they are showing. |
| SUG-6 | The bar keeps its height when empty, so the app above does not resize while typing. |
| SUG-7 | Suggestions can be turned on or off in the LaceKey app and are on by default. Turning them off removes the bar. The change applies right away. |

A terminal does not tell the keyboard when a program is asking for a password, so suggestions can appear there too.

### Emoji

| ID | Requirement |
| --- | --- |
| EMO-1 | The emoji key opens a picker on both layers. It types nothing by itself. |
| EMO-2 | Tapping an emoji types it and keeps the picker open. `ABC` returns to the keys. |
| EMO-3 | The picker has the same height as the keyboard, groups emoji by category, and hides emoji the phone cannot draw. |
| EMO-4 | The picker has a delete key that repeats while held. |
| EMO-5 | The first tab shows up to 40 recently used emoji, newest first. The picker opens there once there are any. Picks in password fields, or in fields that ask keyboards not to learn, are not saved. |
| EMO-6 | Emoji can be searched by English or Indonesian words. The keys type into the search, not the app, and the search is never saved. |
| EMO-7 | While searching, `Enter` picks the first result, and `Esc`, the emoji key, or `✕` returns to the picker. |
| EMO-8 | Skin tones are not offered. |

### Paste

| ID | Requirement |
| --- | --- |
| PST-1 | `PASTE` inserts the clipboard text unchanged. |
| PST-2 | Pasting text with a line break into a terminal asks for confirmation first, because the shell may run it. |

### Privacy

[`PRIVACY.md`](../PRIVACY.md) explains these for users.

| ID | Requirement |
| --- | --- |
| PRV-1 | The app does not request the `INTERNET` permission. |
| PRV-2 | Typed text, key names, touch coordinates, and clipboard content are never stored, and never logged in release builds. |
| PRV-3 | The clipboard is read only when the user presses `PASTE`. |

### Reliability

| ID | Requirement |
| --- | --- |
| REL-1 | Rotating the screen or switching apps leaves no key stuck or repeating. |
| REL-2 | An engine error does not crash the app the user is typing in. |
| REL-3 | A new APK installs over the previous one without uninstalling it. |

## Tuning

Hold times and distances are starting points, not requirements. Their current values are in the [`lace-input-engine`](../.agents/skills/lace-input-engine/SKILL.md) skill. They should change based on how the keyboard feels in real use.

## First usable version

The first version is ready for daily use when:

- every requirement above is met in portrait mode;
- the engine tests and the phone checklist in the [`lace-android-ime`](../.agents/skills/lace-android-ime/SKILL.md) skill pass;
- the user can edit code in Termux without switching to another keyboard.

A landscape layout and more settings come later. For now, the only setting is the suggestion switch. Until then, landscape uses the portrait layout without the suggestion bar, squeezed to at most 55% of the screen height.

## Open questions

Ask the user before settling these:

- Should locked modifiers and the symbol layer stay active when switching to another text field?
- What should the landscape layout look like?
- Which settings are needed besides suggestions, height, timing, and sensitivity?

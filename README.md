# Lace Keyboard

An Android keyboard made for writing code in Termux. The input engine is written in Rust, with a thin Kotlin layer for the parts Android only exposes to the JVM.

**[Download the latest APK](https://github.com/theaeltra/Lace-Keyboard/releases/latest)** for Android 8.0 or later on a 64-bit ARM phone.

<p align="center">
  <img src="design/out/phone-termux.png" width="320" alt="Lace Keyboard below a Termux session editing Rust code">
</p>

## Why

Most Android keyboards are designed for chat: symbols are buried, `Esc`, `Ctrl`, and `Tab` are missing, and autocorrect fights with code. Terminal keyboards add the missing keys but often make them too small to hit reliably.

Lace has two priorities, in this order:

1. **Fewer typos.** Tall keys, no dead zones between them, and a touch model that picks the most likely key.
2. **Everything a terminal needs, close at hand.** All 32 ASCII symbols are one flick away from the base layer.

## Layout

| Base layer | Symbol layer |
| --- | --- |
| ![Base layer](design/out/keyboard-base.png) | ![Symbol layer](design/out/keyboard-symbols.png) |

- **Tap** a key for its main character.
- **Flick up** for the small symbol in its corner.
- **Tap the Lace Code key** (`<|>`) to turn those same symbols into full-size keys. Each stays in the position it has on the base layer, so there is only one arrangement to learn.
- **`Ctrl`, `Alt`, `Shift`:** tap for the next key only, double-tap to lock, or hold while pressing another key.
- **Tap the emoji key** to pick emoji by category, search in English or Indonesian, or reuse recent ones. `ABC` returns to the keys.
- **Arrow keys** become `Home`, `PgDn`, `PgUp`, and `End` on the symbol layer.

Each group of special keys has its own color: modifiers are purple, arrows blue, `Esc` and `Backspace` red, and `Enter` pink.

The keyboard is 340 dp tall on a 360 dp wide screen, including the 38 dp suggestion bar, plus the system navigation area. [`design/layout.json`](design/layout.json) is the source of truth for every key and size.

## Previews and suggestions

| Typing | Flicking up |
| --- | --- |
| ![Bubble above the i key](design/out/keyboard-typing.png) | ![Bubble showing the corner symbol](design/out/keyboard-flick.png) |

A bubble shows the character you are about to type, and changes color when a flick will type the corner symbol instead.

The bar above the keys suggests longer words that start with what you typed, from built-in lists of commands, code, English, and Indonesian words. Tapping one types the rest and a space. Nothing is corrected automatically, and Lace does not learn or store your words.

To turn suggestions off, open the LaceKey app and use the **Word suggestions** switch. This also removes the bar, making the keyboard 38 dp shorter.

## Space bar cursor control

Hold the space bar until the keyboard dims, then slide without lifting your finger.

<p align="center">
  <img src="design/out/keyboard-cursor.png" width="320" alt="Keyboard dimmed with the space bar highlighted for cursor control">
</p>

| Slide | Result |
| --- | --- |
| Left or right | Moves one character at a time |
| Up or down | Moves one line at a time |
| Any direction, held near the edge | Keeps moving |
| With `Ctrl` active | Sends `Ctrl` + arrow, which many programs treat as a word jump |
| While holding or after tapping `Shift` | Selects text, like `Shift` + arrow on a computer |

A quick tap still types a space.

Lace sends real arrow keys, so the running program decides what they do. In Vim, Neovim, and nano, up and down move between lines. At a shell prompt, they normally browse command history.

Selection also depends on the program. It works in normal text fields. A plain shell prompt has no such selection, and Vim and Neovim need `:set keymodel=startsel,stopsel`.

## Install

1. Download the APK from the [latest release](https://github.com/theaeltra/Lace-Keyboard/releases/latest) and open it. Android may ask you to allow installs from your browser or file manager.
2. Open **LaceKey**, the name of the installed app, and follow the buttons to enable it and choose it as your keyboard.
3. Try it in the text field on the same screen.

Keep another keyboard installed as a fallback. Lace asks for no permissions; see [`PRIVACY.md`](PRIVACY.md) for how it handles what you type.

Landscape currently uses a squeezed version of the portrait layout, and the only setting is the suggestion switch.

## Architecture

```text
Touch events
    |
    v
Kotlin: InputMethodService + Canvas view
    |  JNI, primitives only
    v
Rust: layout, touch model, gestures, modifiers, suggestions
    |  list of actions
    v
Kotlin: InputConnection --> Termux or any other app
```

Rust decides what each touch means. Kotlin handles what Android only exposes to the JVM: the keyboard service, drawing, haptics, and sending text and keys. Keeping the typing logic in Rust means it can be tested on the phone with `cargo test`, without the Android SDK.

## Documentation

| Document | Contents |
| --- | --- |
| [`docs/SPEC.md`](docs/SPEC.md) | Required behavior, scope, and open questions |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Components, data flow, and design decisions |
| [`design/layout.json`](design/layout.json) | Every key, size, symbol, and color |
| [`PRIVACY.md`](PRIVACY.md) | What Lace can see, and what it does with it |
| [`AGENTS.md`](AGENTS.md) | Guide for working on Lace with AI coding agents |

## Development

Development happens on an Android phone in Termux. APKs are built by GitHub Actions, so the phone does not need Java, Gradle, or the Android SDK.

Test the typing logic on the phone:

```sh
cargo test --workspace
```

To push, wait for the build, then download and install the APK:

```sh
git push
gh run watch
gh run download --name lace-apk --dir ~/lace-apk
termux-open ~/lace-apk/app-release.apk
```

To regenerate the images after editing the layout:

```sh
node design/render.js
```

This always writes SVG files. PNG files are also written if Node can find `@resvg/resvg-js`.

## License

Copyright 2026 Dhia Dhaifullah. Lace Keyboard is available under the [Apache License 2.0](LICENSE).

Emoji search words come from [Unicode CLDR](https://cldr.unicode.org). The emoji list comes from the [Unicode emoji data](https://unicode.org/Public/emoji/16.0/emoji-test.txt), © Unicode, Inc., under the [Unicode License](https://www.unicode.org/license.txt).

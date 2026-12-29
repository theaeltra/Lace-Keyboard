# Lace Keyboard architecture

This document explains how Lace is structured and why. For required behavior, see [SPEC.md](SPEC.md).

**Status:** the engine, the JNI bridge, the app, and the build workflow exist. Settings and a landscape layout do not.

## Overview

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

Rust decides what a touch means. Kotlin passes touches in and carries out the result.

## Components

| Part | Language | Owns | Must not contain |
| --- | --- | --- | --- |
| `lace-core` | Rust | Key selection, gestures, modifiers, layers, cursor control, suggestions, timing rules | Android types, JNI, clock access, threads, I/O |
| `lace-jni` | Rust | Conversion between JNI types and `lace-core` | Typing decisions |
| `app` | Kotlin | IME lifecycle, drawing, haptics, timers, clipboard, sending text and keys | Key selection or gesture rules |

Dependencies point one way: `app` → `lace-jni` → `lace-core`.

## Structure

```text
.
├── AGENTS.md              Entry point for AI coding agents
├── .agents/skills/        Detailed instructions for each area
├── .github/workflows/     APK build
├── app/                   Kotlin Android app
├── crates/
│   ├── lace-core/
│   └── lace-jni/
├── design/
│   ├── layout.json        Source of truth for the layout
│   ├── render.js          Generates the images
│   └── out/               Generated SVG and PNG files
└── docs/
    ├── ARCHITECTURE.md
    └── SPEC.md
```

## How input flows

### Typing a letter

1. The view receives a touch-down and passes its position in dp, pointer ID, and event time to the engine.
2. The engine selects a key and returns a visual change. The view redraws.
3. On release, the engine returns the character to type.
4. The service sends it to the focused app with `commitText`.

With `Ctrl` or `Alt` active, the service sends a key event with modifier flags instead, because `commitText` cannot carry modifiers.

### Holding the space bar

1. The space bar is pressed. The engine sets a deadline for the hold.
2. The app schedules a callback for that deadline and calls `tick`.
3. The engine enters cursor control and returns a haptic and a visual action.
4. Each step of movement returns an arrow action, which the service sends as a D-pad key event.
5. On release, the engine returns to normal and types nothing.

### Suggesting words

1. The engine follows the characters it returns and keeps only the current word.
2. After each action, the service asks for the word and its suggestions, and the view draws them in the bar.
3. Touches that start in the bar never reach the engine as touches. Tapping a word calls `accept`, which returns the remaining characters to type.
4. In normal text fields, the service compares the word with the text before the cursor. If they differ, it tells the engine to forget the word. Terminals have no text to compare.

### Picking emoji

The engine returns an action when the emoji key is tapped. The service then shows `EmojiPanel` over the keys and sends each pick with `commitText`. The engine forgets the current word, because it does not see what is picked. The emoji come from `app/src/main/assets/emoji.txt`, with one emoji and its search words per line and a blank line between categories.

While searching, the panel shrinks to a strip above the keys, and the service sends typed text to the panel instead of the app. `EmojiList` does the matching. Recent emoji are kept in `Preferences`.

The engine never reads the clock or waits. After every call, the app asks for `next_deadline` and reschedules its callback.

## Layout data

`design/layout.json` is bundled into the APK at build time. Both sides read the same file:

- Rust uses it to select keys.
- Kotlin uses it only to draw them.

Kotlin must not use its drawn rectangles for hit testing. Visible keys have gaps between them, but touch areas do not.

## State and threads

- One `Engine` holds all typing state. Kotlin keeps only what it needs to draw.
- All engine calls happen on the main thread, so no locking is needed.
- The engine resets when the input field changes, which cancels touches and timers. It does not reset when an app restarts input in the same field, because that can happen between two fast key presses.
- Android recreates the view on rotation. The app then starts a new engine, so the drawing and the engine always agree. This also clears locked modifiers and the symbol layer.
- Kotlin owns the engine's lifetime through a handle and must destroy it exactly once.

## Failure handling

- Rust panics are caught before they cross JNI.
- If there is no `InputConnection`, the action is dropped.
- If the engine or its layout fails to load, the keyboard shows an error and a button to switch keyboards. Otherwise the user could be left unable to type.

## Decisions

| Decision | Reason | Cost |
| --- | --- | --- |
| Typing logic in Rust | It can be tested in Termux with `cargo test`, without the Android SDK | Needs a JNI bridge |
| A Kotlin layer | Android starts a keyboard through a subclass of `InputMethodService` | Two languages |
| Primitives across JNI | Few calls and no Java objects created per key | Actions must be encoded as integers |
| Suggestions from fixed word lists | Nothing typed has to be stored | Names from the user's own code are not suggested |
| One `Canvas` view | Full control over drawing and multi-touch | Accessibility support must be added by hand |
| Real arrow keys for cursor control | Works in terminals, which have no text to query | The running program decides what up and down do |
| APKs built by GitHub Actions | The phone has no Java, Gradle, or Android SDK | Each app change needs a CI build |
| `arm64-v8a` only | It covers the target phone and keeps builds simple | Other devices are unsupported |

## Testing

| Level | Where | Covers |
| --- | --- | --- |
| Engine tests | Termux and CI | Typing, modifiers, cursor, and suggestion requirements |
| Bridge test | Termux and CI | Rust and Kotlin use the same action codes |
| Kotlin unit tests | CI | Key codes for every ASCII character, reading `layout.json` |
| APK build | CI | Kotlin, JNI library, packaging, permissions, and signature |
| Phone checklist | User's phone | Termux behavior, comfort, rotation, and app switching |

## Details

| Topic | Skill |
| --- | --- |
| Layout and drawing | [`lace-keyboard-design`](../.agents/skills/lace-keyboard-design/SKILL.md) |
| Engine interface, algorithms, and tuning | [`lace-input-engine`](../.agents/skills/lace-input-engine/SKILL.md) |
| JNI functions and sending input to Termux | [`lace-android-ime`](../.agents/skills/lace-android-ime/SKILL.md) |
| Tool versions, CI, and signing | [`lace-build-ci`](../.agents/skills/lace-build-ci/SKILL.md) |

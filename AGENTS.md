# Instructions for AI agents

Lace is an Android keyboard for coding in Termux: Rust for typing logic, Kotlin for the Android layer. The user develops on the phone itself and usually writes in Indonesian. Reply in the user's language; keep code and documentation in English.

## Where to look

| Question | Source |
| --- | --- |
| What should it do? | [`docs/SPEC.md`](docs/SPEC.md) |
| How is it structured? | [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) |
| What are the keys and sizes? | [`design/layout.json`](design/layout.json) |
| How do I work on a specific area? | The matching skill in [`.agents/skills`](.agents/skills) |

If these disagree, tell the user and fix the mismatch. Until then, `layout.json` wins for keys and sizes, and `SPEC.md` wins for behavior.

Load the matching skill before changing code. OpenCode discovers them automatically; with other agents, read the `SKILL.md` file directly.

- `lace-keyboard-design`: layout, sizes, colors, and drawing
- `lace-input-engine`: `crates/lace-core`, including gestures, modifiers, cursor control, and suggestions
- `lace-android-ime`: `app`, `crates/lace-jni`, and Termux input
- `lace-build-ci`: Gradle, GitHub Actions, signing, releases, and installing

## Rules

- Keep typing decisions in `lace-core`, with no Android dependencies.
- Do not build the APK on the phone or install Java, Gradle, or the Android SDK. GitHub Actions builds it.
- Never add the `INTERNET` permission, and never log or store typed text.
- Do not add autocorrect. Suggestions may only add text after the user taps one, and must never learn or store words.
- Ask before pushing, creating signing keys, changing repository secrets, or publishing a release.
- Report what was actually tested. A passing build does not show that typing feels right; only the user can confirm that on the phone.

## Checks

Run these before finishing a Rust change:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

After changing `design/layout.json`, run `node design/render.js` and look at the images.

When behavior changes, update `docs/SPEC.md` in the same change. If it affects what Lace reads, keeps, or shows, update `PRIVACY.md` too.

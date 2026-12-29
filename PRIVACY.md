# Privacy

A keyboard sees everything you type. Lace is built so that none of it leaves the keyboard except as text in the app you are typing in.

- **No permissions.** Lace does not request `INTERNET` or any other permission. The build fails if the APK contains one.
- **No storage or logs.** Typed text, emoji searches, key names, touch positions, and clipboard content are never saved or logged.
- **No learning.** Suggestions come from word lists built into the app. Only the word you are typing is kept, in memory, to find matches. You can turn suggestions off in the LaceKey app.
- **What is saved.** Lace stores whether suggestions are on, and up to 40 recently used emoji, only on your phone. Emoji picked in password fields or private fields, such as incognito tabs, are not saved. Clearing the app's data in Android settings removes the list.
- **Clipboard only on request.** Lace reads the clipboard only when you press `PASTE`.
- **No accounts, analytics, or ads.**

## Password fields

Suggestions and key previews are turned off in password fields.

A terminal does not tell the keyboard when it is asking for a password, as `sudo` does. Previews still appear there, and so can suggestions that match what you type. Nothing is stored in that case either.

## Checking this yourself

The requirements are PRV-1 to PRV-3 in [`docs/SPEC.md`](docs/SPEC.md). The permission check is in [`.github/workflows/build.yml`](.github/workflows/build.yml).

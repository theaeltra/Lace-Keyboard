---
name: lace-keyboard-design
description: Use when changing or drawing the Lace Keyboard layout, including key positions, sizes, symbols, colors, labels, pressed states, key previews, landscape mode, or the images in design/out.
---

# Lace keyboard design

The user makes frequent typos on other keyboards. Judge every design change by whether it makes keys easier to hit, then by appearance.

## Source of truth

`design/layout.json` defines rows, key widths, labels, flick symbols, the symbol layer, and colors. The app must use this data rather than a second hard-coded copy.

After changing it:

1. Run `node design/render.js`. PNG output needs `@resvg/resvg-js`; install it outside the repository and set `NODE_PATH` to its `node_modules`.
2. Look at the generated PNG files. Check for clipped labels and uneven baselines.
3. Update `docs/SPEC.md` and `README.md` if the behavior or total height changed.

### Fields

| Field | Meaning |
| --- | --- |
| `heightDp` | Row height including the gap |
| `insetColumns` | Empty columns on each side of the row |
| `w` | Key width in columns |
| `flick` | Symbol produced by flicking up |
| `sym` | What the key becomes on the symbol layer; without it, the key is unchanged |
| `role: "trackpad"` | Holding the key starts cursor control |
| `style` | Colors from `styles`; without it, the key uses `key` and `label` from `colors` |
| `icon` | Drawing used instead of a label |
| `suggestionBarDp` | Height of the bar above the first row, not included in the row heights |
| `homing` | Draws a small marker, as on F and J |

## Layout rules

- Each row's widths plus both insets must total exactly 10 columns.
- Letter rows stay at least 54 dp tall. Ten columns on a 360 dp screen leave only 36 dp of width, so height is what makes the keys easier to hit.
- Do not add an eleventh column in portrait.
- All 32 ASCII symbols must be reachable on both layers without a third layer.
- A key's `flick` symbol and its symbol-layer tap must match. Do not move a symbol on only one layer.
- `z`, `x`, `v`, and `b` have no flick. Their symbol-layer actions are `F11`, `F12`, `PASTE`, and `DEL`. Keep `PASTE` off the base layer: an accidental paste can run commands in a shell.
- Keep `Backspace`, `Enter`, `Shift`, and `Ctrl` at the outer edges with a width of 1.5 columns.
- Keep the suggestion bar's height when it is empty. Only turning suggestions off removes it. Resizing the terminal while typing is distracting.
- Use `styles` by purpose: `modifier`, `navigation`, `danger` (`Esc`, `Backspace`), `accent` (`Enter`), and `laceCode` (the symbol key, matching the Lace Code icon). Leave character keys plain.

## Visible keys and touch areas

These are separate:

- The **visible key** is inset from its cell by half of `keyGapDp` on each side.
- The **touch area** has no gaps. Every point on the keyboard belongs to a key, including the space beside `a` and `l`.

Never use the visible rectangle for hit testing. See the `lace-input-engine` skill for key selection.

## Drawing

- Use one custom Android `View` with `Canvas`, not one view per key and not Compose.
- Create `Paint`, `Path`, and `RectF` objects ahead of time. Do not allocate in `onDraw`.
- Redraw when state changes. Do not run a continuous animation loop.
- Show the pressed state on the first frame after touch-down, with no fade-in. A short fade-out is fine.
- Draw key previews above the finger, over the other keys. The suggestion bar gives the top row room for them, so no popup is needed.
- Easily confused characters such as `` ` `` `'` `,` `.` `;` `:` must be easy to tell apart in previews.
- Convert dp using the current display metrics. Never hard-code pixels.

## State appearance

| State | Appearance |
| --- | --- |
| Pressed | `keyPressed` fill |
| Modifier active for one key | `accent` outline |
| Modifier locked | `accent` fill with `onAccent` label |
| Preview | Bubble in `keyPressed`, or `accent` with the corner symbol once a flick is long enough |
| Cursor control | Other keys except modifiers at 28% opacity, space bar in `accent` with four arrows |

Do not distinguish states by color alone; one-key and locked modifiers differ by outline and fill for this reason.

## Landscape

There is no landscape design yet. Do not stretch the portrait layout: it would cover most of the screen. Propose a shorter layout and render it before writing app code.

Until then, `KeyboardView` hides the suggestion bar and squeezes the portrait layout to at most 55% of the screen height. This is a stopgap; remove it when landscape has its own layout.

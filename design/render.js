// Renders design/layout.json to SVG, plus PNG when @resvg/resvg-js is installed.
// Usage: node design/render.js
const fs = require('fs')
const path = require('path')

const layout = JSON.parse(fs.readFileSync(path.join(__dirname, 'layout.json'), 'utf8'))
const outDir = path.join(__dirname, 'out')
const W = layout.referenceWidthDp
const unit = W / layout.columns
const gap = layout.keyGapDp
const c = layout.colors
const kbHeight = layout.rows.reduce((sum, row) => sum + row.heightDp, 0)
const NAV = 24

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

const text = (s, x, y, size, fill, extra = '') =>
  `<text x="${x}" y="${y + size * 0.355}" font-size="${size}" fill="${fill}" text-anchor="middle" ${extra}>${esc(s)}</text>`

const stroke = (d, color, width = 1.8) =>
  `<path d="${d}" fill="none" stroke="${color}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"/>`

const arrow = {
  left: (x, y, s) => `M${x + s} ${y}H${x - s}M${x - s * 0.25} ${y - s * 0.75}L${x - s} ${y}L${x - s * 0.25} ${y + s * 0.75}`,
  right: (x, y, s) => `M${x - s} ${y}H${x + s}M${x + s * 0.25} ${y - s * 0.75}L${x + s} ${y}L${x + s * 0.25} ${y + s * 0.75}`,
  up: (x, y, s) => `M${x} ${y + s}V${y - s}M${x - s * 0.75} ${y - s * 0.25}L${x} ${y - s}L${x + s * 0.75} ${y - s * 0.25}`,
  down: (x, y, s) => `M${x} ${y - s}V${y + s}M${x - s * 0.75} ${y + s * 0.25}L${x} ${y + s}L${x + s * 0.75} ${y + s * 0.25}`,
}

function icon(name, x, y, color) {
  if (arrow[name]) return stroke(arrow[name](x, y, 6), color)
  if (name === 'shift')
    return stroke(`M${x} ${y - 9}L${x + 9} ${y}H${x + 4.5}V${y + 7.5}H${x - 4.5}V${y}H${x - 9}Z`, color)
  if (name === 'backspace')
    return stroke(
      `M${x - 11} ${y}L${x - 4} ${y - 7.5}H${x + 10}V${y + 7.5}H${x - 4}ZM${x} ${y - 3}L${x + 6} ${y + 3}M${x + 6} ${y - 3}L${x} ${y + 3}`,
      color,
    )
  if (name === 'enter')
    return stroke(`M${x + 9} ${y - 7}V${y + 2}H${x - 9}M${x - 4} ${y - 3}L${x - 9} ${y + 2}L${x - 4} ${y + 7}`, color, 2)
  if (name === 'space') {
    let dots = ''
    for (let i = -3; i <= 3; i++) dots += `<circle cx="${x + i * 9}" cy="${y}" r="1.4" fill="${c.hint}"/>`
    return dots
  }
  return ''
}

function keycap(key, x, y, w, h, opts) {
  const sym = opts.layer === 'sym' ? key.sym : null
  const face = sym ? { icon: undefined, flick: undefined, ...sym } : key
  const active = opts.active === key.id
  const accent = key.style === 'accent' || active
  const fill = accent ? c.accent : key.style === 'modifier' ? c.keyModifier : c.key
  const color = accent ? c.onAccent : c.label
  const cx = x + w / 2
  const cy = y + h / 2
  const dim = opts.active && !active ? ' opacity="0.28"' : ''
  let out = `<g${dim}><rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${layout.cornerRadiusDp}" fill="${fill}"/>`
  if (active) {
    ;['left', 'up', 'down', 'right'].forEach((dir, i) => {
      out += icon(dir, cx + (i - 1.5) * 30, cy, c.onAccent)
    })
  } else if (face.icon) {
    out += icon(face.icon, cx, cy, color)
  } else {
    const len = face.label.length
    const size = len === 1 ? (h > 42 ? 22 : 18) : len > 4 ? 8.5 : len === 4 && w < 40 ? 9.5 : 12.5
    out += text(face.label, cx, cy + (face.flick || (!sym && /^[a-z]$/.test(key.id)) ? 4 : 0), size, color)
  }
  if (face.flick) out += text(face.flick, x + w - 5 - face.flick.length * 2.8, y + 9.5, face.flick.length > 1 ? 9 : 12, c.hint)
  if (key.homing) out += `<rect x="${cx - 5}" y="${y + h - 5}" width="10" height="1.6" rx="0.8" fill="${c.hint}"/>`
  return out + '</g>'
}

function keyboard(opts = {}) {
  let out = `<rect width="${W}" height="${kbHeight + NAV}" fill="${c.background}"/>`
  let y = 0
  for (const row of layout.rows) {
    let x = (row.insetColumns || 0) * unit
    for (const key of row.keys) {
      const w = key.w * unit
      out += keycap(key, x + gap.horizontal / 2, y + gap.vertical / 2, w - gap.horizontal, row.heightDp - gap.vertical, opts)
      x += w
    }
    y += row.heightDp
  }
  return out + `<rect x="${W / 2 - 54}" y="${kbHeight + 13}" width="108" height="4" rx="2" fill="${c.label}" opacity="0.7"/>`
}

const wrap = (w, h, body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" font-family="Roboto, sans-serif">${body}</svg>\n`

function phone(opts) {
  const H = 820
  const g = '#9BD6A3'
  const b = '#9DB8F2'
  const p = c.accent
  const t = '#DAD5CC'
  const lines = [
    [['~/lace', b], [' $ ', p], ['nvim src/touch.rs', t]],
    [],
    [['  1 ', '#6F6678'], ['pub fn ', p], ['nearest', b], ['(p: Point, keys: &[Key])', t]],
    [['  2 ', '#6F6678'], ['    -> Option<KeyId> {', t]],
    [['  3 ', '#6F6678'], ['    keys.iter()', t]],
    [['  4 ', '#6F6678'], ['        .map(|k| (k.id, k.', t], ['score', b], ['(p)))', t]],
    [['  5 ', '#6F6678'], ['        .max_by(|a, b| {', t]],
    [['  6 ', '#6F6678'], ['            a.1.total_cmp(&b.1)', t]],
    [['  7 ', '#6F6678'], ['        })', t]],
    [['  8 ', '#6F6678'], ['        .map(|(id, _)| id)', t]],
    [['  9 ', '#6F6678'], ['}', t]],
    [],
    [['-- INSERT --', g]],
  ]
  let out = `<rect width="${W}" height="${H}" fill="#0E0C10"/>`
  out += `<text x="20" y="25" font-size="13" fill="${c.label}">20:26</text>`
  lines.forEach((parts, i) => {
    const spans = parts.map(([s, f]) => `<tspan fill="${f}">${esc(s)}</tspan>`).join('')
    out += `<text xml:space="preserve" x="10" y="${64 + i * 20}" font-size="13" font-family="Droid Sans Mono, monospace">${spans}</text>`
  })
  out += `<rect x="190" y="152" width="2" height="16" fill="${c.accent}"/>`
  const top = H - kbHeight - NAV
  return wrap(W, H, out + `<g transform="translate(0 ${top})">${keyboard(opts)}</g>`)
}

const board = (opts) => wrap(W, kbHeight + NAV, keyboard(opts))
const images = {
  'keyboard-base': board({}),
  'keyboard-symbols': board({ layer: 'sym' }),
  'keyboard-cursor': board({ active: 'space' }),
  'phone-termux': phone({}),
}

let Resvg = null
try {
  Resvg = require('@resvg/resvg-js').Resvg
} catch {
  console.warn('@resvg/resvg-js not found: writing SVG only')
}

fs.mkdirSync(outDir, { recursive: true })
for (const [name, svg] of Object.entries(images)) {
  fs.writeFileSync(path.join(outDir, `${name}.svg`), svg)
  if (!Resvg) continue
  const png = new Resvg(svg, {
    fitTo: { mode: 'width', value: 1080 },
    font: {
      fontFiles: ['/system/fonts/RobotoStatic-Regular.ttf', '/system/fonts/DroidSansMono.ttf'],
      loadSystemFonts: false,
      defaultFontFamily: 'Roboto',
    },
  })
    .render()
    .asPng()
  fs.writeFileSync(path.join(outDir, `${name}.png`), png)
}
console.log(`Rendered ${Object.keys(images).length} images to ${outDir} (${kbHeight}dp keyboard)`)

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
const BAR = layout.suggestionBarDp
const keysHeight = layout.rows.reduce((sum, row) => sum + row.heightDp, 0)
const kbHeight = BAR + keysHeight
const NAV = 52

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

// The Lace Code app icon, from its docs/logo.svg, drawn 26 dp wide and centered on 0,0.
const LACE_CODE =
  '<rect x="-36" y="-36" width="72" height="72" rx="17" fill="#1F1F1F"/>' +
  '<g fill="none" stroke-width="6" stroke-linecap="round" stroke-linejoin="round">' +
  '<path d="M-10-14-24 0l14 14M10-14 24 0 10 14" stroke="#F2A7B5"/><path d="M0-12v24" stroke="#F5F0E8"/></g>'

function icon(name, x, y, color) {
  if (name === 'lace-code') return `<g transform="translate(${x} ${y}) scale(${26 / 72})">${LACE_CODE}</g>`
  if (name === 'emoji')
    return (
      `<circle cx="${x}" cy="${y}" r="9" fill="none" stroke="${color}" stroke-width="1.8"/>` +
      stroke(`M${x - 3} ${y - 3}V${y - 2}M${x + 3} ${y - 3}V${y - 2}M${x - 4} ${y + 2.5}Q${x} ${y + 6.5} ${x + 4} ${y + 2.5}`, color)
    )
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
  const pressed = opts.pressed === key.id
  const style = layout.styles[key.style] || { key: c.key, label: c.label }
  const fill = active ? c.accent : pressed ? c.keyPressed : style.key
  const color = active ? c.onAccent : pressed ? c.label : style.label
  const cx = x + w / 2
  const cy = y + h / 2
  const modifier = ['ctrl', 'alt', 'shift'].includes(key.id)
  const dim = opts.active && !active && !modifier ? ' opacity="0.28"' : ''
  let out = `<g${dim}><rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${layout.cornerRadiusDp}" fill="${fill}"/>`
  if (opts.oneShot === key.id)
    out += `<rect x="${x + 1}" y="${y + 1}" width="${w - 2}" height="${h - 2}" rx="${layout.cornerRadiusDp - 1}" fill="none" stroke="${c.accent}" stroke-width="2"/>`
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

function bubble(label, x, y, w, flicked) {
  const width = Math.max(w + 12, 44)
  const left = Math.min(Math.max(x + w / 2 - width / 2, 2), W - 2 - width)
  const top = y - 54
  const fill = flicked ? c.accent : c.keyPressed
  return (
    `<rect x="${left}" y="${top}" width="${width}" height="50" rx="14" fill="${fill}"/>` +
    text(label, left + width / 2, top + 25, label.length > 1 ? 16 : 28, flicked ? c.onAccent : c.label)
  )
}

function suggestionBar(words) {
  const slot = W / 3
  let out = ''
  words.forEach((word, i) => {
    out += text(word, slot * (i + 0.5), BAR / 2 + 1, 15, c.label)
    if (i > 0) out += `<rect x="${slot * i - 0.5}" y="${BAR / 2 - 7}" width="1" height="16" fill="${c.keyPressed}"/>`
  })
  return out
}

function keyboard(opts = {}) {
  let out = `<rect width="${W}" height="${kbHeight + NAV}" fill="${c.background}"/>` + suggestionBar(opts.words || [])
  let top = ''
  let y = BAR
  for (const row of layout.rows) {
    let x = (row.insetColumns || 0) * unit
    for (const key of row.keys) {
      const w = key.w * unit
      out += keycap(key, x + gap.horizontal / 2, y + gap.vertical / 2, w - gap.horizontal, row.heightDp - gap.vertical, opts)
      if (opts.pressed === key.id)
        top = bubble(opts.flicked ? key.flick : key.label, x + gap.horizontal / 2, y + gap.vertical / 2, w - gap.horizontal, opts.flicked)
      x += w
    }
    y += row.heightDp
  }
  return out + top + `<rect x="${W / 2 - 54}" y="${kbHeight + NAV - 11}" width="108" height="4" rx="2" fill="${c.label}" opacity="0.7"/>`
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
  'keyboard-typing': board({ pressed: 'i', words: ['git', 'give', 'given'] }),
  'keyboard-flick': board({ pressed: 'i', flicked: true, words: ['git', 'give', 'given'] }),
  'keyboard-cursor': board({ active: 'space', oneShot: 'shift' }),
  'phone-termux': phone({ words: ['nearest', 'need', 'new'] }),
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

import { expect, test } from 'vitest'
import css from './styles.css?raw'

/** What the stylesheet declares for a selector, over all the rules that name exactly it. */
function declared(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  return [...css.matchAll(new RegExp(`(?:^|[}/])\\s*${escaped}\\s*\\{([^}]*)\\}`, 'gm'))].map((rule) => rule[1]).join(';')
}

test('a table in an answer keeps a short column whole and scrolls when it is too wide', () => {
  // A long word or an address must not widen the panel, so an answer breaks anywhere. In a table cell that would
  // let the column shrink to one character: line numbers then stand one digit to a line (seen in the window).
  // The test environment lays nothing out, so this holds the rules that the browser was measured with.
  expect(css.length).toBeGreaterThan(1000)
  expect(declared('.answer')).toMatch(/overflow-wrap:\s*anywhere/)
  expect(declared('.answer th, .answer td')).toMatch(/overflow-wrap:\s*break-word/)
  expect(declared('.answer table')).toMatch(/display:\s*block/)
  expect(declared('.answer table')).toMatch(/overflow-x:\s*auto/)
})

type Rgb = [number, number, number]
type Scheme = Record<'page' | 'desk' | 'rule' | 'ink' | 'soft' | 'pencil' | 'pencil-wash' | 'red' | 'red-wash' | 'marker' | 'marker-wash' | 'ok' | 'highlight', string>
const COLOURS = ['desk', 'highlight', 'ink', 'marker', 'marker-wash', 'ok', 'page', 'pencil', 'pencil-wash', 'red', 'red-wash', 'rule', 'soft']

/** The colour schemes at the head of the stylesheet: each block that names a page, by the name a preview wears it with. */
function schemes(): Record<string, Scheme> {
  const found: Record<string, Scheme> = {}
  for (const block of css.matchAll(/([^{}]*\[data-scheme='[a-z-]+'\][^{}]*)\{([^}]*--page:[^}]*)\}/g)) {
    const name = /\[data-scheme='([a-z-]+)'\]/.exec(block[1] ?? '')?.[1] ?? ''
    found[name] = Object.fromEntries([...(block[2] ?? '').matchAll(/--([a-z-]+):\s*(#[0-9a-f]{6});/g)].map((value) => [value[1], value[2]])) as Scheme
  }
  return found
}
/** One scheme, which must be there. */
function scheme(name: string): Scheme {
  const found = schemes()[name]
  if (found === undefined) throw new Error(`no scheme ${name} in the stylesheet`)
  return found
}
const linear = (hex: string): Rgb => {
  const channel = (at: number) => {
    const c = parseInt(hex.slice(at, at + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  return [channel(1), channel(3), channel(5)]
}
const luminance = (hex: string) => {
  const [r, g, b] = linear(hex)
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}
/** The contrast of two colours as WCAG counts it. */
function contrast(a: string, b: string): number {
  const light = Math.max(luminance(a), luminance(b))
  const dark = Math.min(luminance(a), luminance(b))
  return (light + 0.05) / (dark + 0.05)
}

const LIGHT = ['standard', 'chalk', 'mist', 'sepia', 'sand', 'distinct', 'contrast'].map((name) => `light-${name}`)
const DARK = ['standard', 'slate', 'midnight', 'olive', 'lagoon', 'distinct', 'contrast'].map((name) => `dark-${name}`)

test('every colour scheme the settings offer is in the stylesheet, with every colour', () => {
  const found = schemes()
  expect(Object.keys(found).sort()).toEqual([...LIGHT, ...DARK].sort())
  for (const [name, colours] of Object.entries(found)) {
    expect(Object.keys(colours).sort(), name).toEqual(COLOURS)
    expect(css, name).toContain(`stroke='%23${colours.soft.slice(1)}'`) // the arrow of a choice is drawn in the scheme's grey
    expect(luminance(colours.page) > 0.5, `${name} is as light or dark as its name`).toBe(name.startsWith('light-'))
  }
})

test('every colour scheme reaches the contrast of WCAG AA for its text, and the high-contrast ones AAA', () => {
  // each ink on each ground it is written on: the page, the desk around it (status bar, panels) and its own wash
  const pairs: [keyof Scheme, keyof Scheme][] = [
    ['ink', 'page'], ['ink', 'desk'], ['ink', 'pencil-wash'], ['ink', 'marker-wash'], ['ink', 'red-wash'],
    ['soft', 'page'], ['soft', 'desk'],
    ['pencil', 'page'], ['pencil', 'desk'], ['pencil', 'pencil-wash'],
    ['red', 'page'], ['red', 'desk'], ['red', 'red-wash'],
    ['marker', 'page'], ['marker', 'marker-wash'],
    ['ok', 'page'], ['ok', 'desk'],
  ]
  for (const [name, colours] of Object.entries(schemes())) {
    const least = name.endsWith('-contrast') ? 7 : 4.5
    for (const [ink, ground] of pairs) expect(contrast(colours[ink], colours[ground]), `${name}: ${ink} on ${ground}`).toBeGreaterThanOrEqual(least)
    // strong lines in place of faint ones: a line of the high-contrast schemes is seen as a control's edge must be (WCAG 1.4.11)
    if (name.endsWith('-contrast')) expect(contrast(colours.rule, colours.page), `${name}: lines`).toBeGreaterThanOrEqual(3)
  }
})

/** A colour as someone without one kind of cone sees it (Machado, Oliveira and Fernandes 2009, full severity), in CIELAB. */
function seenWithout(cone: 'red' | 'green', hex: string): Rgb {
  const [r0, g0, b0] = linear(hex)
  const mix = (m: Rgb) => Math.min(1, Math.max(0, m[0] * r0 + m[1] * g0 + m[2] * b0))
  const rows: [Rgb, Rgb, Rgb] = cone === 'red' ? [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]] : [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]]
  const [r, g, b] = [mix(rows[0]), mix(rows[1]), mix(rows[2])]
  const f = (t: number) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116)
  const [x, y, z] = [f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047), f(0.2126 * r + 0.7152 * g + 0.0722 * b), f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883)]
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)]
}

test('the schemes for colour blindness keep what went wrong and what is done apart without red against green', () => {
  const apart = (cone: 'red' | 'green', a: string, b: string) => {
    const [one, other] = [seenWithout(cone, a), seenWithout(cone, b)]
    return Math.hypot(one[0] - other[0], one[1] - other[1], one[2] - other[2])
  }
  for (const cone of ['red', 'green'] as const) {
    for (const name of ['light-distinct', 'dark-distinct']) expect(apart(cone, scheme(name).red, scheme(name).ok), `${name}, without the ${cone} cone`).toBeGreaterThan(40)
    // the measure tells something: in the standard colours the two come close for such eyes
    expect(apart(cone, scheme('light-standard').red, scheme('light-standard').ok)).toBeLessThan(40)
  }
})

import { expect, test } from 'vitest'
import { READ, SEEN, accentOn, contrast, rgbOf } from './colour'
import css from './styles.css?raw'

/** The page and the ink of every colour scheme in the stylesheet. */
function grounds(): { name: string; page: string; ink: string }[] {
  const found = []
  for (const block of css.matchAll(/([^{}]*\[data-scheme='[a-z-]+'\][^{}]*)\{([^}]*--page:[^}]*)\}/g)) {
    const name = /\[data-scheme='([a-z-]+)'\]/.exec(block[1] ?? '')?.[1] ?? ''
    const value = (key: string) => new RegExp(`--${key}:\\s*(#[0-9a-f]{6});`).exec(block[2] ?? '')?.[1] ?? ''
    found.push({ name, page: value('page'), ink: value('ink') })
  }
  return found
}

test('contrast is counted as WCAG counts it', () => {
  expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 5)
  expect(contrast('#777777', '#777777')).toBe(1)
  expect(contrast('#767676', '#ffffff')).toBeGreaterThanOrEqual(4.5) // the grey that just passes on white
  expect(rgbOf('#1D5ea8')).toEqual([29, 94, 168])
  expect(rgbOf('blue')).toBeNull()
})

test('any accent colour stands apart from the page of every scheme, and the text on it can be read', () => {
  const schemes = grounds()
  expect(schemes.length).toBe(14)
  // the hard ones: white, black, the greys between, pale and strong colours, and each scheme's own page
  const chosen = ['#ffffff', '#000000', '#808080', '#c0c0c0', '#404040', '#fff1b8', '#ffff00', '#00ff00', '#ff0000', '#0000ff', '#ff00ff', '#00ffff', '#d6336c', '#0b7285', '#1d2025', ...schemes.map((scheme) => scheme.page)]
  for (const scheme of schemes) {
    for (const colour of chosen) {
      const drawn = accentOn(colour, scheme.page, scheme.ink)
      expect(contrast(drawn.colour, scheme.page), `${colour} on ${scheme.name}`).toBeGreaterThanOrEqual(SEEN)
      expect(contrast(drawn.colour, drawn.text), `text on ${colour} in ${scheme.name}`).toBeGreaterThanOrEqual(READ)
    }
  }
})

test('a colour that stands apart already is drawn as chosen, and one that does not is said to be changed', () => {
  expect(accentOn('#D6336C', '#ffffff', '#17191e')).toEqual({ colour: '#d6336c', text: '#ffffff', isChanged: false })
  const pale = accentOn('#fff1b8', '#ffffff', '#17191e')
  expect(pale.isChanged).toBe(true)
  expect(pale.colour).not.toBe('#fff1b8')
  // the same colour needs no change where the page is dark
  expect(accentOn('#fff1b8', '#1d2025', '#e6e8ec').isChanged).toBe(false)
  // what is no colour is the ink
  expect(accentOn('', '#ffffff', '#17191e').colour).toBe('#17191e')
})

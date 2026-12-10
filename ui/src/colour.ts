// Colours as numbers: how far two are apart for the eye (WCAG's contrast), and the accent colour an
// author chose as it is drawn on a ground. The window's own colours are in `styles.css`; only the
// accent is worked out here, because it is any colour and has to be readable on every scheme.

type Rgb = [number, number, number]

/** A colour written as #rrggbb, or null for anything else. */
export function rgbOf(hex: string): Rgb | null {
  const found = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex.trim())
  return found === null ? null : [parseInt(found[1] ?? '', 16), parseInt(found[2] ?? '', 16), parseInt(found[3] ?? '', 16)]
}

const hexOf = (rgb: Rgb) => `#${rgb.map((part) => Math.round(part).toString(16).padStart(2, '0')).join('')}`

/** How light a colour is, as WCAG counts it: 0 for black, 1 for white. */
export function luminance(hex: string): number {
  const [r, g, b] = (rgbOf(hex) ?? [0, 0, 0]).map((part) => {
    const share = part / 255
    return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4
  }) as Rgb
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

/** The contrast of two colours as WCAG counts it: 1 for the same, 21 for black on white. */
export function contrast(a: string, b: string): number {
  const light = Math.max(luminance(a), luminance(b))
  const dark = Math.min(luminance(a), luminance(b))
  return (light + 0.05) / (dark + 0.05)
}

function mixed(from: string, to: string, share: number): string {
  const a: Rgb = rgbOf(from) ?? [0, 0, 0]
  const b: Rgb = rgbOf(to) ?? [0, 0, 0]
  return hexOf([a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share, a[2] + (b[2] - a[2]) * share])
}

/** A line or a filled shape is seen against its ground from here on (WCAG 1.4.11), and text is read on its ground from here on (1.4.3). */
export const SEEN = 3
export const READ = 4.5

/**
 * The accent as it is drawn on a page: the chosen colour, moved towards the ink step by step until it stands
 * apart from the page, and the colour of the text that is written on it. `isChanged` says that it is not
 * drawn as chosen, which the settings tell the author.
 */
export function accentOn(chosen: string, page: string, ink: string): { colour: string; text: string; isChanged: boolean } {
  let colour = rgbOf(chosen) === null ? ink : chosen.toLowerCase()
  for (let step = 1; step <= 10 && contrast(colour, page) < SEEN; step++) colour = mixed(chosen, ink, step / 10)
  // the scheme's own page or ink where one of them can be read on it, else black or white: one of the two always can
  const text = [page, ink, '#ffffff', '#000000'].find((candidate) => contrast(colour, candidate) >= READ) ?? (luminance(colour) > 0.18 ? '#000000' : '#ffffff')
  return { colour, text, isChanged: colour !== chosen.toLowerCase() }
}

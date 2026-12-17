import { expect, test } from 'vitest'
import { keysOf } from './preferences'

test('a key pressed with AltGr types a character and is no shortcut, though Windows reports it as Ctrl with Alt', () => {
  // ² on a German keyboard: AltGr+2
  expect(keysOf(new KeyboardEvent('keydown', { key: '²', code: 'Digit2', ctrlKey: true, altKey: true, modifierAltGraph: true }))).toBeNull()
  // the same keys held by hand are the shortcut they always were
  expect(keysOf(new KeyboardEvent('keydown', { key: '2', code: 'Digit2', ctrlKey: true, altKey: true }))).toBe('Mod-Alt-2')
  expect(keysOf(new KeyboardEvent('keydown', { key: 's', code: 'KeyS', ctrlKey: true }))).toBe('Mod-s')
})

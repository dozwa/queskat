import { expect, test } from 'vitest'
import addresses from '../../fixtures/addresses.json'
import { reachOf } from './address'
import { PROVIDERS } from './settings'

test('each address is judged by the host a call would reach, as the app judges it', () => {
  for (const [address, expected] of addresses as [string, string][]) expect([address, reachOf(address)]).toEqual([address, expected])
})

test('every provider the set-up offers by name has an encrypted address, and one the table holds', () => {
  const table = new Map(addresses as [string, string][])
  expect(PROVIDERS.map(provider => provider.name)).toEqual(['OpenAI', 'Google Gemini', 'Mistral', 'OpenRouter'])
  for (const { name, address } of PROVIDERS) expect([name, reachOf(address), table.get(address)]).toEqual([name, 'encrypted', 'encrypted'])
})

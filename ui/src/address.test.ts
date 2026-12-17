import { expect, test } from 'vitest'
import addresses from '../../fixtures/addresses.json'
import { reachOf } from './address'

test('each address is judged by the host a call would reach, as the app judges it', () => {
  for (const [address, expected] of addresses as [string, string][]) expect([address, reachOf(address)]).toEqual([address, expected])
})

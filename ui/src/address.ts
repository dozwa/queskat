/**
 * How what is sent to an address travels, judged while the author types it. The app judges it again
 * before anything is sent (`crates/backends/src/address.rs`); `fixtures/addresses.json` holds both to the same.
 */
export type Reach = 'encrypted' | 'thisComputer' | 'ownNetwork' | 'refused'

const OWN_ENDINGS = ['.local', '.lan', '.internal', '.home.arpa']

export function reachOf(address: string): Reach {
  if (address.trim() === '') return 'encrypted'
  let url: URL
  try {
    url = new URL(address.trim())
  } catch {
    return 'refused'
  }
  if ((url.protocol !== 'http:' && url.protocol !== 'https:') || url.hostname === '') return 'refused'
  const [isHere, isOwn] = placeOf(url.hostname)
  return isHere ? 'thisComputer' : url.protocol === 'https:' ? 'encrypted' : isOwn ? 'ownNetwork' : 'refused'
}

/** Whether a host is this computer, and whether it is in the author's own network. */
function placeOf(host: string): [boolean, boolean] {
  if (host.startsWith('[')) {
    const first = parseInt(host.slice(1).split(':')[0] || '0', 16)
    return [host === '[::1]', (first & 0xfe00) === 0xfc00 || (first & 0xffc0) === 0xfe80]
  }
  if (/^\d+\.\d+\.\d+\.\d+$/.test(host)) {
    const [a, b] = host.split('.').map(Number) as [number, number]
    return [a === 127 || host === '0.0.0.0', a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168) || (a === 169 && b === 254)]
  }
  return [host === 'localhost', !host.includes('.') || OWN_ENDINGS.some(ending => host.endsWith(ending))]
}

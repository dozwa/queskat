//! Where an address leads: whom a key belongs to, and whether a key and the text may go there. The
//! address is read by the parser the requests are made with, never by cutting text, so that what is
//! judged here is where a call goes.

use queskat_core::said;
use queskat_core::said::Said;
use reqwest::Url;

/// How what is sent to an address travels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Over https.
    Encrypted,
    /// It does not leave this computer.
    ThisComputer,
    /// Unencrypted, to a server in the author's own network: allowed, and said at the field.
    OwnNetwork,
    /// Unencrypted through the internet, or no address at all.
    Refused,
}

/// Endings of names that no server on the internet has.
const OWN_ENDINGS: [&str; 4] = [".local", ".lan", ".internal", ".home.arpa"];

/// How what is sent to `base_url` travels; empty is the provider's own address, which is encrypted.
/// The window judges an address while it is typed (`ui/src/address.ts`); both are held to `fixtures/addresses.json`.
pub fn reach(base_url: &str) -> Reach {
    let base_url = base_url.trim();
    if base_url.is_empty() {
        return Reach::Encrypted;
    }
    let Ok(url) = Url::parse(base_url) else { return Reach::Refused };
    let (scheme, Some(host)) = (url.scheme(), url.host_str()) else { return Reach::Refused };
    if !matches!(scheme, "http" | "https") {
        return Reach::Refused;
    }
    let name = host.trim_start_matches('[').trim_end_matches(']');
    let (is_here, is_own) = match name.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => (ip.is_loopback() || ip.is_unspecified(), ip.is_private() || ip.is_link_local()),
        Ok(std::net::IpAddr::V6(ip)) => (ip.is_loopback(), ip.segments()[0] & 0xfe00 == 0xfc00 || ip.segments()[0] & 0xffc0 == 0xfe80),
        Err(_) => (name == "localhost", !name.contains('.') || OWN_ENDINGS.iter().any(|ending| name.ends_with(ending))),
    };
    match (is_here, scheme, is_own) {
        (true, _, _) => Reach::ThisComputer,
        (_, "https", _) => Reach::Encrypted,
        (_, _, true) => Reach::OwnNetwork,
        _ => Reach::Refused,
    }
}

/// Whether a call may go to `base_url`: nothing is sent unencrypted through the internet.
pub fn allowed(base_url: &str) -> Result<(), Said> {
    match reach(base_url) {
        Reach::Refused => Err(said!(
            "ai.address-refused",
            "The editor sends nothing to {address}: an API's address begins with https://. With http:// your key and your text would go unencrypted, so that is only for a server on this computer or in your own network. Change the address in the settings.",
            address = base_url.trim().to_string()
        )),
        _ => Ok(()),
    }
}

/// Who is reached at an address: scheme, host and port, with nothing of its path or of a name in it. None for no address.
pub fn origin(base_url: &str) -> Option<String> {
    let url = Url::parse(base_url.trim()).ok().filter(Url::has_host)?;
    Some(url.origin().ascii_serialization())
}

/// The host an address names, with its port where it says one: who the text is sent to, in words.
pub fn host(base_url: &str) -> String {
    match Url::parse(base_url.trim()) {
        Ok(url) => match (url.host_str(), url.port()) {
            (Some(host), Some(port)) => format!("{host}:{port}"),
            (host, _) => host.unwrap_or_default().to_string(),
        },
        Err(_) => base_url.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_address_is_judged_by_the_host_a_call_would_reach() {
        let table: Vec<(String, String)> = serde_json::from_str(include_str!("../../../fixtures/addresses.json")).unwrap();
        for (address, expected) in table {
            let found = match reach(&address) {
                Reach::Encrypted => "encrypted",
                Reach::ThisComputer => "thisComputer",
                Reach::OwnNetwork => "ownNetwork",
                Reach::Refused => "refused",
            };
            assert_eq!(found, expected, "{address}");
            assert_eq!(allowed(&address).is_err(), expected == "refused", "{address}");
        }
    }

    #[test]
    fn who_is_reached_is_scheme_host_and_port_and_never_a_sign_in_in_the_address() {
        assert_eq!(origin("https://API.openai.com:443/v1/").as_deref(), Some("https://api.openai.com"));
        assert_eq!(origin("http://localhost:11434/v1").as_deref(), Some("http://localhost:11434"));
        assert_eq!(origin("https://me:secret@gate.example.org/v1?x=1").as_deref(), Some("https://gate.example.org"));
        assert_eq!(origin("gate.example.org"), None);
        assert_eq!(host("https://me:secret@gate.example.org:8443/v1"), "gate.example.org:8443");
    }
}

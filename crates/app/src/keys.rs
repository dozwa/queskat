//! Which key goes where. A key is kept in the system's key store under the kind of provider and the
//! address it was given for (scheme, host and port), and is handed out for that address alone: one
//! that was typed for Anthropic does not go to a gateway because the address was changed.
//!
//! Until 0.3.3 a key was kept by the kind of provider alone. Such a key is taken over once, for the
//! address that was set then; for any other address the author types the key that belongs there.

use crate::preferences::{changing, read_json, write_json};
use crate::BackendSettings;
use queskat_backends::{address, anthropic, openai};
use queskat_core::stored::STATE;
use serde_json::json;
use std::path::Path;

/// The providers that take a key.
pub const KINDS: [&str; 2] = ["anthropic", "openai-compatible"];
/// The entry that says keys are kept by address. It is in the key store itself, so it cannot be lost apart from the keys.
const BY_ADDRESS: &str = "keys are kept by address";

/// The system's key store, or a stand-in for it.
pub trait KeyStore {
    fn get(&self, name: &str) -> Result<Option<String>, String>;
    fn set(&self, name: &str, value: &str) -> Result<(), String>;
    fn remove(&self, name: &str) -> Result<(), String>;
}

fn own_address(backend: &str) -> Option<&'static str> {
    match backend {
        "anthropic" => Some(anthropic::DEFAULT_BASE_URL),
        "openai-compatible" => Some(openai::OPENAI_BASE_URL),
        _ => None,
    }
}

/// The name a key is kept under; None for a provider that takes none, and for no address.
fn name_of(backend: &str, base_url: &str) -> Option<String> {
    let own = own_address(backend)?;
    let origin = address::origin(if base_url.trim().is_empty() { own } else { base_url })?;
    Some(format!("{backend} {origin}"))
}

/// The key for a provider at an address. `from_environment` is a key of Anthropic's that the author
/// set for their programs (`ANTHROPIC_API_KEY`): it serves where none is stored, at Anthropic's own address.
pub fn key_for(store: &dyn KeyStore, backend: &str, base_url: &str, from_environment: Option<String>) -> Option<String> {
    let name = name_of(backend, base_url)?;
    let is_anthropic = Some(&name) == name_of("anthropic", "").as_ref();
    let is_there = |key: &String| !key.trim().is_empty();
    store.get(&name).ok().flatten().filter(is_there).or_else(|| from_environment.filter(|_| is_anthropic).filter(is_there))
}

/// Keeps a key for a provider at an address.
pub fn keep(store: &dyn KeyStore, backend: &str, base_url: &str, key: &str) -> Result<(), String> {
    let name = name_of(backend, base_url).ok_or("it belongs to no address")?;
    store.set(&name, key.trim())
}

/// Takes over a key that was kept by its provider alone, for the address in the general settings
/// (`general`), and for no other. Done once. Where the key store does not answer, nothing is changed
/// and the next start tries again, for the address that is noted here the first time (`state.json`).
pub fn take_over(store: &dyn KeyStore, state: Option<&Path>, general: &BackendSettings) -> Result<(), String> {
    let set_then = noted(state, general);
    if store.get(BY_ADDRESS)?.is_some() {
        return Ok(());
    }
    let backend = set_then.backend.as_str();
    if let (true, Some(name)) = (KINDS.contains(&backend), name_of(backend, &set_then.base_url)) {
        if let Some(key) = store.get(backend)?.filter(|key| !key.trim().is_empty()) {
            if store.get(&name)?.is_none() {
                store.set(&name, &key)?;
                if store.get(&name)?.as_deref() != Some(key.as_str()) {
                    return Err("the key store did not keep the key".into());
                }
            }
            store.remove(backend)?;
        }
    }
    store.set(BY_ADDRESS, "1")
}

/// The provider and address that were set when keys first went by address.
fn noted(state: Option<&Path>, general: &BackendSettings) -> BackendSettings {
    let Some(state) = state else { return general.clone() };
    let _one = changing();
    let mut json = read_json(state, &STATE);
    let was = &json["keysTakenOverFor"];
    if let (Some(backend), Some(base_url)) = (was["backend"].as_str(), was["baseUrl"].as_str()) {
        return BackendSettings { backend: backend.into(), base_url: base_url.into(), ..general.clone() };
    }
    json["keysTakenOverFor"] = json!({ "backend": general.backend, "baseUrl": general.base_url });
    let _ = write_json(state, &STATE, &json);
    general.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Memory {
        kept: RefCell<BTreeMap<String, String>>,
        is_locked: Cell<bool>,
    }

    impl KeyStore for Memory {
        fn get(&self, name: &str) -> Result<Option<String>, String> {
            if self.is_locked.get() {
                return Err("locked".into());
            }
            Ok(self.kept.borrow().get(name).cloned())
        }
        fn set(&self, name: &str, value: &str) -> Result<(), String> {
            if self.is_locked.get() {
                return Err("locked".into());
            }
            self.kept.borrow_mut().insert(name.into(), value.into());
            Ok(())
        }
        fn remove(&self, name: &str) -> Result<(), String> {
            self.kept.borrow_mut().remove(name);
            Ok(())
        }
    }

    fn at(backend: &str, base_url: &str) -> BackendSettings {
        BackendSettings { backend: backend.into(), base_url: base_url.into(), ..Default::default() }
    }

    #[test]
    fn a_key_is_handed_out_for_the_address_it_was_given_for_and_for_no_other() {
        let store = Memory::default();
        keep(&store, "anthropic", "", " sk-1 ").unwrap();
        let key = |backend: &str, base_url: &str| key_for(&store, backend, base_url, None);
        // the provider's own address, however it is written
        for same in ["", "https://api.anthropic.com", "https://API.anthropic.com:443/", "https://api.anthropic.com/v1"] {
            assert_eq!(key("anthropic", same).as_deref(), Some("sk-1"), "{same}");
        }
        for other in [
            "http://api.anthropic.com",
            "https://api.anthropic.com:8443",
            "https://gate.example.org",
            "https://api.anthropic.com.example.org",
            "https://api.anthropic.com@example.org",
            "no address",
        ] {
            assert_eq!(key("anthropic", other), None, "{other}");
        }
        assert_eq!(key("openai-compatible", "https://api.anthropic.com"), None);
        assert_eq!(key("claude-code", ""), None);
        assert!(keep(&store, "openai-compatible", "no address", "sk-2").is_err());
    }

    #[test]
    fn a_key_from_the_environment_goes_to_anthropic_itself_alone() {
        let store = Memory::default();
        let key = |backend: &str, base_url: &str| key_for(&store, backend, base_url, Some("sk-env".into()));
        assert_eq!(key("anthropic", "").as_deref(), Some("sk-env"));
        assert_eq!(key("anthropic", "https://gate.example.org"), None);
        assert_eq!(key("openai-compatible", ""), None);
        keep(&store, "anthropic", "", "sk-stored").unwrap();
        assert_eq!(key("anthropic", "").as_deref(), Some("sk-stored"));
    }

    #[test]
    fn a_key_kept_by_its_provider_alone_is_taken_over_once_for_the_address_set_then() {
        let store = Memory::default();
        store.set("openai-compatible", "sk-gate").unwrap();
        store.set("anthropic", "sk-claude").unwrap();
        let gate = at("openai-compatible", "https://gate.example.org/v1");
        take_over(&store, None, &gate).unwrap();
        assert_eq!(key_for(&store, "openai-compatible", "https://gate.example.org/v1", None).as_deref(), Some("sk-gate"));
        assert_eq!(store.get("openai-compatible").unwrap(), None);
        // whose address is not known stays where it is, and is given to nobody
        assert_eq!(store.get("anthropic").unwrap().as_deref(), Some("sk-claude"));
        assert_eq!(key_for(&store, "anthropic", "", None), None);
        // another address set later gets nothing of it
        take_over(&store, None, &at("anthropic", "https://elsewhere.example.org")).unwrap();
        assert_eq!(key_for(&store, "anthropic", "https://elsewhere.example.org", None), None);
    }

    #[test]
    fn a_key_store_that_did_not_answer_is_asked_again_for_the_address_of_the_first_time() {
        let folder = std::env::temp_dir().join(format!("queskat-keys-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let state = folder.join("state.json");
        let store = Memory::default();
        store.set("anthropic", "sk-1").unwrap();
        store.is_locked.set(true);
        assert!(take_over(&store, Some(&state), &at("anthropic", "")).is_err());
        store.is_locked.set(false);
        assert_eq!(store.get("anthropic").unwrap().as_deref(), Some("sk-1"));
        // the author changed the address before the next start
        take_over(&store, Some(&state), &at("anthropic", "https://gate.example.org")).unwrap();
        assert_eq!(key_for(&store, "anthropic", "https://gate.example.org", None), None);
        assert_eq!(key_for(&store, "anthropic", "", None).as_deref(), Some("sk-1"));
        let _ = std::fs::remove_dir_all(&folder);
    }
}

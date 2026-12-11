//! Usage figures: nothing without consent, nothing but counts with it, and what arrives at the
//! server is what the editor showed. The server here is a listener on this computer.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use crypto_box::aead::OsRng;
use crypto_box::SecretKey;
use queskat_app::preferences::Preferences;
use queskat_app::sealed;
use queskat_app::usage::{self, Counted, Sender};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Duration;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("queskat-usage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn on_disk(file: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

/// A server on this computer that takes one message, answers with `status` and gives back what it got.
fn server(status: u16) -> (String, std::thread::JoinHandle<Value>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://127.0.0.1:{}/usage", listener.local_addr().unwrap().port());
    let got = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0u8; 4096];
        let body = loop {
            let read = stream.read(&mut buffer).unwrap();
            request.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&request).into_owned();
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let length: usize = head.lines().find_map(|line| line.to_lowercase().strip_prefix("content-length:").map(|n| n.trim().parse().unwrap())).unwrap_or(0);
                if body.len() >= length {
                    break body.to_string();
                }
            }
            assert!(read > 0, "the request ended early");
        };
        stream.write_all(format!("HTTP/1.1 {status} X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").as_bytes()).unwrap();
        serde_json::from_str(&body).unwrap()
    });
    (address, got)
}

fn sender() -> Sender {
    Sender { installation: "0123456789abcdef".into(), version: "0.9.0".into(), system: "macos aarch64".into() }
}

#[test]
fn the_figures_go_to_the_makers_server_once_the_statement_is_complete_and_a_draft_asks_nobody() {
    // as the editor is built now: the maker's server over HTTPS, and a statement with no part left to fill in
    assert_eq!(usage::server(None).as_deref(), Some(usage::SERVER));
    assert!(usage::SERVER.starts_with("https://") && usage::SERVER.ends_with("/usage"));
    assert!(usage::is_complete(usage::statement("en")) && usage::is_complete(usage::statement("de")));
    assert!(usage::is_complete("Everything is said.") && !usage::is_complete("Stored at [[hosting provider and country]]."));
    // a trial address is this computer or nothing
    assert_eq!(usage::server(Some("http://127.0.0.1:4000/usage")).as_deref(), Some("http://127.0.0.1:4000/usage"));
    assert_eq!(usage::server(Some("https://collect.example.org/usage")), None);
    // both statements say what is sent and that it needs consent
    assert!(usage::statement("en").contains("only with your separate consent") && usage::statement("de").contains("nur mit Ihrer gesonderten Einwilligung"));
    // the standard is no
    assert!(!Preferences::default().usage_ping && !Preferences::default().usage_figures);
}

#[test]
fn consent_makes_a_random_number_and_taking_it_back_deletes_it() {
    let folder = Folder::new("consent");
    let state = folder.0.join("state.json");
    std::fs::write(&state, r#"{ "lastDocument": "/work/thesis.md" }"#).unwrap();
    let ids = std::cell::Cell::new(0);
    let new_id = || {
        ids.set(ids.get() + 1);
        format!("random-{}", ids.get())
    };
    assert!(!usage::was_asked(&state));
    assert_eq!(usage::installation(&state), None);

    // a no is remembered as an answer, and makes no number
    usage::decided(&state, &Preferences::default(), &new_id);
    assert!(usage::was_asked(&state));
    assert_eq!(usage::installation(&state), None);
    assert_eq!(on_disk(&state)["lastDocument"], "/work/thesis.md", "what else is remembered stays");

    // either consent makes one, and it stays the same while one stands
    usage::decided(&state, &Preferences { usage_ping: true, ..Default::default() }, &new_id);
    assert_eq!(usage::installation(&state).as_deref(), Some("random-1"));
    let both = Preferences { usage_ping: true, usage_figures: true, ..Default::default() };
    usage::decided(&state, &both, &new_id);
    assert_eq!(usage::installation(&state).as_deref(), Some("random-1"));

    // figures that wait are dropped when that consent is taken back; the number goes with the last consent
    usage::keep_waiting(&state, &json!({ "kind": "session" }));
    usage::decided(&state, &Preferences { usage_ping: true, ..Default::default() }, &new_id);
    assert_eq!(usage::take_waiting(&state), None);
    assert_eq!(usage::installation(&state).as_deref(), Some("random-1"));
    usage::decided(&state, &Preferences::default(), &new_id);
    assert_eq!(usage::installation(&state), None);
    assert!(usage::was_asked(&state));
    // agreeing again later is a new installation, not the old one
    usage::decided(&state, &both, &new_id);
    assert_eq!(usage::installation(&state).as_deref(), Some("random-2"));

    // waiting figures are handed out once
    usage::keep_waiting(&state, &json!({ "kind": "session", "minutes": 3 }));
    assert_eq!(usage::take_waiting(&state), Some(json!({ "kind": "session", "minutes": 3 })));
    assert_eq!(usage::take_waiting(&state), None);
}

#[test]
fn what_is_sent_is_counts_and_the_editors_own_names() {
    let mut counted = Counted::default();
    counted.opened("/Users/marta/Promotion/Kapitel 3.md", 1000);
    counted.saved(1040);
    counted.saved(1010); // deleting words takes nothing back
    counted.saved(1025);
    counted.opened("/Users/marta/Promotion/Kapitel 4.md", 200);
    counted.saved(260);
    counted.opened("/Users/marta/Promotion/Kapitel 3.md", 1025);
    counted.request("anthropic", "claude-opus-5-5");
    counted.request("anthropic", "claude-opus-5-5");
    counted.request("openai-compatible", "gemma3:4b");
    counted.request("fake:/Users/marta/scripts/answer.json", "my model \"private\"");

    assert_eq!(usage::start_message(&sender()), json!({ "kind": "start", "installation": "0123456789abcdef", "version": "0.9.0", "system": "macos aarch64" }));
    let session = usage::session_message(&sender(), &counted, Duration::from_secs(47 * 60 + 30));
    assert_eq!(
        session,
        json!({
            "kind": "session", "installation": "0123456789abcdef", "version": "0.9.0", "system": "macos aarch64",
            "minutes": 47, "aiRequests": 4,
            "aiRequestsBy": { "anthropic": { "claude-opus-5-5": 2 }, "openai-compatible": { "gemma3:4b": 1 }, "scripted": { "mymodelprivate": 1 } },
            "documents": 2, "wordsAdded": 115
        })
    );
    let sent = session.to_string();
    for gone in ["marta", "Promotion", "Kapitel", "/Users", "answer.json"] {
        assert!(!sent.contains(gone), "'{gone}' would be sent: {sent}");
    }
}

/// What the server does with what arrives: opens it with its private key and takes the filling off.
fn opened(arrived: &Value, secret: &SecretKey) -> Value {
    let sealed = BASE64.decode(arrived["sealed"].as_str().unwrap()).unwrap();
    serde_json::from_slice(&secret.unseal(&sealed).expect("it opens with the key it was sealed for")).unwrap()
}

#[tokio::test]
async fn the_server_gets_the_message_sealed_and_opens_exactly_what_the_editor_showed() {
    let secret = SecretKey::generate(&mut OsRng);
    let (address, got) = server(204);
    let message = usage::start_message(&sender());
    usage::send_for(&address, &message, &secret.public_key()).await.unwrap();
    let arrived = got.join().unwrap();
    // nothing of the message is readable in what was sent
    assert_eq!(arrived.as_object().unwrap().keys().collect::<Vec<_>>(), ["v", "key", "sealed"]);
    assert_eq!((&arrived["v"], arrived["key"].as_str()), (&json!(1), Some(sealed::key_id(&secret.public_key()).as_str())));
    for plain in ["0123456789abcdef", "0.9.0", "macos", "start"] {
        assert!(!arrived.to_string().contains(plain), "'{plain}' is readable on the way");
    }
    assert_eq!(opened(&arrived, &secret), message);

    let (address, got) = server(500);
    assert_eq!(usage::send_for(&address, &message, &secret.public_key()).await.unwrap_err(), "The server answered 500.");
    got.join().unwrap();

    // nobody there: said without the address
    let gone = usage::send("http://127.0.0.1:9/usage", &message).await.unwrap_err();
    assert!(gone.starts_with("The figures could not be sent") && !gone.contains("127.0.0.1"), "{gone}");
}

#[test]
fn a_sealed_message_opens_with_its_key_only_and_its_length_says_little() {
    let secret = SecretKey::generate(&mut OsRng);
    let public = secret.public_key();
    let start = usage::start_message(&sender());
    let sealed_start = sealed::seal(&start, &public).unwrap();
    assert_eq!(opened(&sealed_start, &secret), start);
    // another key does not open it
    let other = SecretKey::generate(&mut OsRng);
    assert!(other.unseal(&BASE64.decode(sealed_start["sealed"].as_str().unwrap()).unwrap()).is_err());
    // sealing the same message twice gives two different texts of the same length
    let again = sealed::seal(&start, &public).unwrap();
    assert_ne!(sealed_start["sealed"], again["sealed"]);
    // another system and version, the same length: every sign of use is filled up to one size
    let elsewhere = usage::start_message(&Sender { installation: "fedcba9876543210".into(), version: "0.12.34-alpha".into(), system: "windows x86_64".into() });
    let length = |sealed: &Value| BASE64.decode(sealed["sealed"].as_str().unwrap()).unwrap().len();
    assert_eq!(length(&sealed_start), length(&sealed::seal(&elsewhere, &public).unwrap()));
    assert_eq!(length(&sealed_start), sealed::SIZES[0] + 48, "the smallest size, the sender's one-time key and the tag");
    // a session with many models takes the next size, and one too long for the longest is not sealed
    let mut counted = Counted::default();
    for n in 0..12 {
        counted.request("openai-compatible", &format!("a-model-with-a-long-name-number-{n}:latest"));
    }
    let session = usage::session_message(&sender(), &counted, Duration::from_secs(600));
    assert_eq!(length(&sealed::seal(&session, &public).unwrap()), sealed::SIZES[1] + 48);
    assert_eq!(opened(&sealed::seal(&session, &public).unwrap(), &secret), session);
    assert!(sealed::seal(&json!({ "kind": "session", "much": "x".repeat(5000) }), &public).is_err());
}

#[test]
fn the_built_in_key_is_a_key_and_has_the_name_it_says() {
    let public = sealed::KEY.public_key().expect("32 bytes in base64");
    assert_eq!(sealed::key_id(&public), sealed::KEY.id, "the id is the start of the key's SHA-256: the server finds its private key by it");
    assert_eq!(sealed::seal(&usage::start_message(&sender()), &public).unwrap()["key"], sealed::KEY.id);
}

#[test]
fn only_the_functions_on_the_list_are_counted_and_the_message_holds_nothing_but_their_counts() {
    use queskat_app::diagnostics::Seen;
    let seen = |kind: &str, name: &str, ok: bool, count: u32| Seen { kind: kind.into(), name: name.into(), ok, count, ..Seen::default() };
    let mut counted = Counted::default();
    counted.seen(&[
        seen("use", "format:bold", true, 3),
        seen("use", "look:calm", true, 1),
        seen("view", "tab:log", true, 1),
        seen("view", "dialog:export", true, 2),
        seen("call", "saveDocument", true, 4),
        seen("use", "format:bold", true, 1),
        // a command that failed was not a function used; what is not on the list is not counted, whatever it is called
        seen("call", "exportDocument", false, 1),
        seen("call", "getSettings", true, 9),
        seen("use", "My thesis about Anna.md", true, 1),
        seen("view", "tab:/Users/me/secret", true, 1),
        seen("error", "format:bold", false, 1),
    ]);
    let message = usage::features_message(&sender(), &counted);
    assert_eq!(
        message,
        json!({
            "kind": "features", "installation": "0123456789abcdef", "version": "0.9.0", "system": "macos aarch64",
            "used": { "did:saveDocument": 4, "dialog:export": 2, "format:bold": 4, "look:calm": 1, "tab:log": 1 }
        })
    );
    // every name that can be sent is one of the editor's own: a kind, a colon, letters
    for name in usage::FEATURES {
        let (kind, what) = name.split_once(':').expect(name);
        assert!(["format", "look", "tab", "dialog", "did"].contains(&kind) && !what.is_empty() && what.chars().all(|c| c.is_ascii_alphabetic()) && name.len() <= 40, "{name}");
    }
    // the session's figures say nothing of them, and the other way round
    assert!(usage::session_message(&sender(), &counted, std::time::Duration::ZERO).get("used").is_none());
}

#[test]
fn the_window_and_the_app_have_the_same_list_of_functions() {
    let window = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/features.ts")).unwrap();
    let listed: Vec<&str> = window.lines().filter_map(|line| line.trim().strip_prefix('\'')?.strip_suffix("',")).collect();
    assert_eq!(listed, usage::FEATURES);
}

#[test]
fn who_answered_before_there_was_a_third_consent_is_asked_once_more_and_counts_that_wait_are_added_up() {
    let folder = Folder::new("third");
    let state = folder.0.join("state.json");
    // as version 0.3.0 left it: asked, with a number
    std::fs::write(&state, r#"{ "usage": { "asked": true, "installation": "random-1" } }"#).unwrap();
    assert!(!usage::was_asked(&state), "asked for two kinds of consent, not for the third");
    assert_eq!(usage::installation(&state).as_deref(), Some("random-1"));
    let new_id = || "random-2".to_string();
    // the consent to the functions alone keeps the number
    let features = Preferences { usage_features: true, ..Default::default() };
    usage::decided(&state, &features, &new_id);
    assert!(usage::was_asked(&state));
    assert_eq!(usage::installation(&state).as_deref(), Some("random-1"));

    // counts that could not be sent wait, and a second closing adds to them
    usage::keep_features_waiting(&state, &json!({ "kind": "features", "installation": "random-1", "used": { "format:bold": 2, "tab:log": 1 } }));
    usage::keep_features_waiting(&state, &json!({ "kind": "features", "installation": "random-1", "used": { "format:bold": 3, "look:calm": 1 } }));
    assert_eq!(usage::take_features_waiting(&state).unwrap()["used"], json!({ "format:bold": 5, "look:calm": 1, "tab:log": 1 }));
    assert_eq!(usage::take_features_waiting(&state), None);
    // taking the consent back drops what waits, and with no consent left the number goes
    usage::keep_features_waiting(&state, &json!({ "kind": "features", "used": { "format:bold": 1 } }));
    usage::decided(&state, &Preferences::default(), &new_id);
    assert_eq!(usage::take_features_waiting(&state), None);
    assert_eq!(usage::installation(&state), None);
    assert!(!Preferences::default().usage_features, "the standard is no");
}

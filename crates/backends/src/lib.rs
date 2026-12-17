//! How the editor reaches a model. Each backend makes one model call; the core's turn runs the
//! tools and writes the log, so guard and log are the same whichever backend answers.

pub mod address;
pub mod anthropic;
pub mod claude_code;
pub mod fake;
pub mod lookup;
pub mod openai;

use queskat_core::backend::BackendError;
use std::time::Duration;

/// How long a model call waits for a connection.
const CONNECT_WAIT: Duration = Duration::from_secs(30);
/// How long a model call waits for the next piece of an answer. An answer may take as long as it likes;
/// this is the silence after which nobody is taken to be there any more (a connection that went away
/// without saying so: a laptop that slept, a network that changed).
pub const SILENCE: Duration = Duration::from_secs(300);

/// The HTTP client of a model call: it gives up after `silence` without a byte, and never waits without end.
/// It follows a server that sends it on only to the same server: the key and the text were meant for that one.
pub(crate) fn client(silence: Duration) -> reqwest::Client {
    let same_server = reqwest::redirect::Policy::custom(|attempt| {
        let is_same = attempt.previous().last().is_some_and(|before| before.origin() == attempt.url().origin());
        if is_same && attempt.previous().len() < 10 {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    reqwest::Client::builder().redirect(same_server).connect_timeout(CONNECT_WAIT.min(silence)).read_timeout(silence).build().unwrap_or_default()
}

/// What the author is told when a call ended because nothing came: `None` when the error is another one.
pub(crate) fn out_of_time(error: &reqwest::Error) -> Option<BackendError> {
    error.is_timeout().then(|| queskat_core::said!("ai.no-answer-in-time", "The AI did not answer in time. Check the connection and ask again.").into())
}

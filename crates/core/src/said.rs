//! What the editor reports to the author, by name, so that the window can say it in its language.
//!
//! The Rust side reported in English sentences, and a German window showed them as they came: an
//! author met English exactly when something went wrong (#67). A [`Said`] is such a report with a
//! name and its values (a file's name, a number, the reason another part gave) besides the English
//! sentence. The window looks the name up in its language and puts the values in; without an entry
//! it shows the English. Everything that is not the window reads the English and nothing else: the
//! technical log, the AI log, a terminal. So a report that is never given a name stays what it was.
//!
//! A report is made where the thing happens:
//!
//! ```
//! use queskat_core::said;
//! let report = said!("export.name-needs-ending", "The export needs a file name that ends in .{ending}.", ending = "pdf");
//! assert_eq!(report.to_string(), "The export needs a file name that ends in .pdf.");
//! ```
//!
//! The name says where it belongs and what it is, in small letters with dashes, and is never changed
//! once a language has it. `fixtures/said.json` lists every name with its English sentence; a test
//! here keeps it true, and a test of the window holds every language to exactly those names and
//! values. Functions hand a report on as `Result<_, Said>`. A plain text becomes a report without a
//! name, and a report becomes its English text, so the two kinds of function call each other freely
//! and a part of the editor is given names when its turn comes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One report: its name, the values its sentence has, and the sentence in English.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    /// Empty for a report that has no name (yet): the window shows its English.
    pub name: String,
    pub values: BTreeMap<String, Part>,
    pub english: String,
}

/// A value in a report: a text as it is (a name, a number, what a program printed), or another report, which the window says in its language too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Part {
    Text(String),
    Said(Box<Said>),
}

impl Part {
    fn english(&self) -> &str {
        match self {
            Part::Text(text) => text,
            Part::Said(said) => &said.english,
        }
    }
}

impl Said {
    /// A report by name. `pattern` is the English sentence with `{value}` where a value goes. Made by [`said!`].
    pub fn new(name: &str, pattern: &str, values: Vec<(&str, Part)>) -> Said {
        let mut english = pattern.to_string();
        for (key, value) in &values {
            let place = format!("{{{key}}}");
            debug_assert!(pattern.contains(&place), "the report {name} has a value {key} that its sentence does not name");
            english = english.replace(&place, value.english());
        }
        Said { name: name.to_string(), values: values.into_iter().map(|(key, value)| (key.to_string(), value)).collect(), english }
    }

    /// A report without a name: a text that comes from elsewhere (the system, a program, a provider) or has no name yet.
    pub fn plain(english: impl Into<String>) -> Said {
        Said { name: String::new(), values: BTreeMap::new(), english: english.into() }
    }
}

/// Makes a [`Said`]: its name, its English sentence, and the values the sentence names.
#[macro_export]
macro_rules! said {
    ($name:literal, $pattern:literal $(, $key:ident = $value:expr)* $(,)?) => {
        $crate::said::Said::new($name, $pattern, vec![$((stringify!($key), $crate::said::Part::from($value))),*])
    };
}

impl std::fmt::Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.english)
    }
}

impl From<Said> for String {
    fn from(said: Said) -> String {
        said.english
    }
}

impl From<String> for Said {
    fn from(english: String) -> Said {
        Said::plain(english)
    }
}

impl From<&str> for Said {
    fn from(english: &str) -> Said {
        Said::plain(english)
    }
}

impl From<Said> for Part {
    fn from(said: Said) -> Part {
        // a text without a name is just a text
        if said.name.is_empty() {
            Part::Text(said.english)
        } else {
            Part::Said(Box::new(said))
        }
    }
}

impl From<&Said> for Part {
    fn from(said: &Said) -> Part {
        said.clone().into()
    }
}

macro_rules! text_parts {
    ($($kind:ty),*) => {$(
        impl From<$kind> for Part {
            fn from(value: $kind) -> Part {
                Part::Text(value.to_string())
            }
        }
    )*};
}
text_parts!(String, &String, &str, &&str, std::borrow::Cow<'_, str>, char, u8, u16, u32, u64, usize, i32, i64, std::io::Error, &std::io::Error);

/// A report reads as its English sentence wherever a text is asked for: in a test, in a log, in a search for a word.
impl std::ops::Deref for Said {
    type Target = str;
    fn deref(&self) -> &str {
        &self.english
    }
}

impl PartialEq<str> for Said {
    fn eq(&self, other: &str) -> bool {
        self.english == other
    }
}

impl PartialEq<&str> for Said {
    fn eq(&self, other: &&str) -> bool {
        self.english == *other
    }
}

impl PartialEq<String> for Said {
    fn eq(&self, other: &String) -> bool {
        &self.english == other
    }
}

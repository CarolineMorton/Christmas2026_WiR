//! Day 12: Christmas Eve
//!
//! This library is shared by the two programs in `src/bin/`:
//!
//! - `server`: the Workshop's web server, built with axum.
//! - `workshop`: the elves' command-line tool, built with clap, which talks
//!   to the server.
//!
//! Anything both of them need, like the `Letter` type, goes here. As you
//! build the pipeline, this is where most of your code will go too.

use serde::{Deserialize, Serialize};

const SAMPLE_LETTERS: &str = include_str!("../data/letters.json");

// --- Letters ----------------------------------------------------------------

/// One letter to Santa.
///
/// It's `Serialize` so the server can send it as JSON, and `Deserialize` so
/// the `workshop` tool can read that JSON back in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub name: String,
    pub town: String,
    pub age: u32,
    /// What they'd like. Not everyone says.
    pub wish: Option<String>,
}

/// What the "Dear Santa" form sends. An empty box on a form arrives as an
/// empty string, not as nothing, so `wish` is a `String` here.
#[derive(Debug, Deserialize)]
pub struct LetterForm {
    pub name: String,
    pub town: String,
    pub age: u32,
    pub wish: String,
}

impl LetterForm {
    /// Tidy the form up into a `Letter`. An empty wish becomes `None`.
    pub fn into_letter(self) -> Letter {
        let wish = self.wish.trim();
        Letter {
            name: self.name.trim().to_string(),
            town: self.town.trim().to_string(),
            age: self.age,
            wish: if wish.is_empty() {
                None
            } else {
                Some(wish.to_string())
            },
        }
    }
}

/// The letters that had already arrived before the form went up, from
/// `data/letters.json`.
pub fn sample_letters() -> Vec<Letter> {
    serde_json::from_str(SAMPLE_LETTERS).expect("data/letters.json should be valid")
}

/// Make text safe to put in a web page. Without this, a child called
/// `<script>` could run code in the elves' browsers. Use it on anything a
/// child typed before you put it in some HTML.
pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// --- The Workshop -----------------------------------------------------------

/// Everything the Workshop knows. The server keeps one of these in an
/// `Arc<Mutex<Workshop>>`, shared by every request.
#[derive(Debug)]
pub struct Workshop {
    pub letters: Vec<Letter>,
    // TODO: as you build the pipeline, add what the Workshop needs to
    // remember. For example: the naughty list, the address book, the
    // chimney record, the wrapped presents, and what's on the sleigh.
}

impl Workshop {
    /// Open the Workshop, with the letters that are already here.
    pub fn open() -> Workshop {
        Workshop {
            letters: sample_letters(),
        }
    }
}

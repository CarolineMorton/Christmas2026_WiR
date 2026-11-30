//! Day 11: All Elves on Deck
//!
//! Part 1 is threads: lots of elves working at once, sharing one tally with
//! `Arc` and `Mutex`. Part 2 is a little async, with tokio.
//!
//! Before you start, add tokio (see the Day 11 README):
//!
//! ```text
//! cargo add -p day-11 tokio --features full,test-util
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-11
//! ```

use std::collections::BTreeMap;

// --- Part 1: threads, Arc and Mutex -----------------------------------------

/// Some elves each wrap some presents, all at the same time, and add one to
/// the shared count for every present they wrap. Each elf gets their own
/// thread. Once they've all finished, give back how many got wrapped.
pub fn wrap_count(elves: usize, presents_each: u32) -> u32 {
    todo!("{elves} elves wrap {presents_each} presents each")
}

/// The town from a letter's sign-off, like Day 10's `town_or`, but as a
/// `String`, so it can be sent from one thread to another.
/// (Already written for you.)
pub fn town_from_letter(letter: &str) -> String {
    letter
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.rsplit_once(" from "))
        .map(|(_, town)| town.trim().to_string())
        .filter(|town| !town.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Share the letters out between some elves, and have them all count how
/// many letters came from each town, on the same tally. Each elf gets their
/// own pile and their own thread. Once they've all finished, give back the
/// tally.
pub fn count_towns(letters: &[String], elves: usize) -> BTreeMap<String, usize> {
    todo!("{elves} elves count the towns in {} letters", letters.len())
}

// --- Part 2: a little async -------------------------------------------------

/// Wrap a gift. The glue takes `seconds` to dry, so wait that long with
/// tokio's clock, then give back `<gift>, wrapped`.
pub async fn wrap(gift: &str, seconds: u64) -> String {
    todo!("wrap {gift} and wait {seconds} seconds")
}

/// Wrap two gifts at the same time.
pub async fn wrap_two(first: &str, second: &str, seconds: u64) -> (String, String) {
    todo!("wrap {first} and {second} at the same time, {seconds} seconds each")
}

/// Wrap every gift at the same time. Give them back in the same order they
/// came in.
pub async fn wrap_all(gifts: Vec<String>, seconds: u64) -> Vec<String> {
    todo!("wrap {gifts:?} at the same time, {seconds} seconds each")
}

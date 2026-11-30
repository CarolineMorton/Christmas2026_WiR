//! Tests for Day 11. You don't need to change this file.
//! Run them with: cargo test -p day-11
//!
//! These tests use tokio, so they won't compile until you've added it
//! (task 1 in the Day 11 README).

use std::collections::BTreeMap;
use std::time::Duration;

use day_11::*;
use tokio::time::Instant;

// --- Part 1: threads, Arc and Mutex -----------------------------------------

#[test]
fn test_one_elf_wrapping() {
    assert_eq!(wrap_count(1, 10), 10, "One elf wrapping 10 presents");
}

#[test]
fn test_lots_of_elves_wrapping() {
    assert_eq!(
        wrap_count(8, 1000),
        8000,
        "8 elves wrapping 1,000 presents each. If this is less than 8,000, some were lost"
    );
}

#[test]
fn test_town_from_letter() {
    assert_eq!(
        town_from_letter("Dear Santa,\n\nLove, Maya from Leeds\n"),
        "Leeds"
    );
    assert_eq!(town_from_letter("Love, Lucy\n"), "Unknown");
}

/// 12 letters: 5 from Leeds, 3 from Bury, 2 from Tromsø, 1 from Galway, and
/// one with no town.
fn letters() -> Vec<String> {
    [
        "Love, Maya from Leeds",
        "Love, Theo from Bury",
        "Love, Zoë May from Tromsø",
        "Love, Ada from Leeds",
        "Siobhán from Galway",
        "Love, Sam from Leeds",
        "Love, Lucy",
        "Love, Sam from Bury",
        "Love, Kit from Leeds",
        "Love, Ivy from Bury",
        "Love, Adam from Leeds",
        "Love, Anna from Tromsø",
    ]
    .iter()
    .map(|sign_off| format!("Dear Santa,\n\nPlease may I have a present.\n\n{sign_off}\n"))
    .collect()
}

fn expected_tally() -> BTreeMap<String, usize> {
    BTreeMap::from([
        ("Bury".to_string(), 3),
        ("Galway".to_string(), 1),
        ("Leeds".to_string(), 5),
        ("Tromsø".to_string(), 2),
        ("Unknown".to_string(), 1),
    ])
}

#[test]
fn test_one_elf_counts_the_towns() {
    assert_eq!(count_towns(&letters(), 1), expected_tally());
}

#[test]
fn test_three_elves_count_the_towns() {
    assert_eq!(
        count_towns(&letters(), 3),
        expected_tally(),
        "Three elves should get the same answer as one"
    );
}

#[test]
fn test_more_elves_than_letters() {
    assert_eq!(
        count_towns(&letters(), 50),
        expected_tally(),
        "50 elves and 12 letters: some elves get nothing to do, and that's fine"
    );
}

#[test]
fn test_no_letters() {
    assert_eq!(
        count_towns(&[], 4),
        BTreeMap::new(),
        "No letters, nothing to count"
    );
}

// --- Part 2: a little async -------------------------------------------------
//
// `start_paused = true` means tokio's clock doesn't really tick: when
// everything is waiting, it jumps straight ahead to the next thing that's
// due. So these tests can check how long the wrapping "took" without
// actually waiting for it.

#[tokio::test(start_paused = true)]
async fn test_wrap() {
    let start = Instant::now();
    let got = wrap("a teddy", 2).await;
    assert_eq!(got, "a teddy, wrapped");
    assert!(
        start.elapsed() >= Duration::from_secs(2),
        "Wrapping should wait for the glue to dry. Use tokio::time::sleep"
    );
}

#[tokio::test(start_paused = true)]
async fn test_wrap_two_at_once() {
    let start = Instant::now();
    let got = wrap_two("a teddy", "a kite", 2).await;
    assert_eq!(
        got,
        (
            "a teddy, wrapped".to_string(),
            "a kite, wrapped".to_string()
        )
    );
    assert!(
        start.elapsed() < Duration::from_secs(4),
        "Two 2-second wraps at once should take 2 seconds, not 4. Took {:?}",
        start.elapsed()
    );
}

#[tokio::test(start_paused = true)]
async fn test_wrap_all_at_once() {
    let gifts = vec![
        "a teddy".to_string(),
        "a kite".to_string(),
        "a bike".to_string(),
        "a book".to_string(),
    ];
    let start = Instant::now();
    let got = wrap_all(gifts, 3).await;
    assert_eq!(
        got,
        vec![
            "a teddy, wrapped",
            "a kite, wrapped",
            "a bike, wrapped",
            "a book, wrapped",
        ],
        "Every gift should be wrapped, in the same order they came in"
    );
    assert!(
        start.elapsed() < Duration::from_secs(6),
        "Four 3-second wraps at once should take 3 seconds, not 12. Took {:?}",
        start.elapsed()
    );
}

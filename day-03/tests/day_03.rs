//! Tests for Day 3. You don't need to change this file.
//! Run them with: cargo test -p day-03

use day_03::fixes::*;
use day_03::*;

/// A Nice child from Leeds, so the tests don't have to write out every field.
fn child(name: &str) -> Child {
    Child {
        name: name.to_string(),
        town: "Leeds".to_string(),
        behaviour: Behaviour::Nice,
    }
}

fn turnips_sleigh() -> Sleigh {
    let mut sleigh = Sleigh::new("Turnip");
    sleigh
        .presents
        .push(Present::new(child("Zoë May"), Gift::Teddy));
    sleigh
        .presents
        .push(Present::new(child("Sam"), Gift::Socks));
    sleigh.presents.push(Present::new(child("Kit"), Gift::Book));
    sleigh
}

// --- Part A ---------------------------------------------------------------

#[test]
fn test_inspecting_only_borrows_the_sleigh() {
    let sleigh = turnips_sleigh();
    let got = inspect_sleigh(&sleigh);
    assert_eq!(
        got, "Turnip is carrying 3 presents",
        "Expected 'Turnip is carrying 3 presents' but got '{got}'"
    );

    // We only *lent* the sleigh to `inspect_sleigh`, so we can still use it.
    assert_eq!(
        sleigh.presents.len(),
        3,
        "Inspecting the sleigh shouldn't change it"
    );
}

#[test]
fn test_loading_changes_the_sleigh() {
    let mut sleigh = Sleigh::new("Clementine");
    assert_eq!(sleigh.presents.len(), 0);
    load_present(&mut sleigh, Present::new(child("Ada"), Gift::Book));
    assert_eq!(
        sleigh.presents.len(),
        1,
        "Pip loaded one present, so there should be 1 on the sleigh"
    );
    assert_eq!(
        sleigh.presents[0],
        Present::new(child("Ada"), Gift::Book),
        "The present on the sleigh should be Ada's book"
    );
}

#[test]
fn test_dispatching_gives_the_sleigh_away() {
    let sleigh = turnips_sleigh();
    let got = dispatch_sleigh(sleigh);
    assert_eq!(
        got, "Turnip has left with 3 presents",
        "Expected 'Turnip has left with 3 presents' but got '{got}'"
    );
    // `sleigh` has been moved into `dispatch_sleigh`. It's gone!
    // Try un-commenting the next line to see what the compiler says:
    // println!("{:?}", sleigh);
}

#[test]
fn test_the_key_changes_hands() {
    let key = SleighKey {
        holder: "Bramble".to_string(),
    };
    let key = hand_over_key(key, "Pip");
    assert_eq!(
        key.holder, "Pip",
        "After the hand-over, Pip should hold the key. Got '{}'",
        key.holder
    );
}

// --- Part B: Pip's broken code in src/fixes.rs ----------------------------

#[test]
fn test_fix_1_works() {
    let (present, tag) = fix_1_present_and_tag();
    assert_eq!(
        present.child.name, "Zoë May",
        "The present should be for Zoë May"
    );
    assert_eq!(present.gift, Gift::Teddy, "The present should be a teddy");
    assert_eq!(
        tag, "A teddy for Zoë May",
        "Expected the tag 'A teddy for Zoë May' but got '{tag}'"
    );
}

#[test]
fn test_fix_2_works() {
    assert_eq!(
        fix_2_load_two(child("Ada"), child("Sam")),
        2,
        "Two presents were loaded, so expected 2"
    );
}

#[test]
fn test_fix_3_works() {
    let presents = vec![
        Present::new(child("Zoë May"), Gift::Teddy),
        Present::new(child("Kit"), Gift::Book),
        Present::new(child("Ada"), Gift::Book),
    ];
    assert_eq!(
        fix_3_count_books(presents),
        (3, 2),
        "Expected 3 presents, 2 of them books"
    );
}

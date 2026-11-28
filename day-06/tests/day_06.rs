//! Tests for Day 6. You don't need to change this file.
//! Run them with: cargo test -p day-06
//!
//! If you see "use of unresolved module or unlinked crate `regex`", you
//! haven't added regex yet. See "Your second crate" in the Day 6 README.

use day_06::*;

const MAYA_LETTER: &str = include_str!("../data/letters/maya.txt");
const THEO_LETTER: &str = include_str!("../data/letters/theo.txt");
const LUCY_LETTER: &str = include_str!("../data/letters/lucy.txt");

fn child(name: &str, town: &str, letter: &str) -> Child {
    Child {
        name: name.to_string(),
        town: town.to_string(),
        behaviour: Behaviour::Nice,
        letter: letter.to_string(),
    }
}

fn entry(name: &str, town: &str, address: &str) -> AddressEntry {
    AddressEntry {
        name: name.to_string(),
        town: town.to_string(),
        address: address.to_string(),
    }
}

/// The usual size of each kind of gift: (weight in kg, width in cm).
fn gift(kind: GiftKind) -> Gift {
    match kind {
        GiftKind::Socks => Gift::new(kind, 1, 10),
        GiftKind::Teddy => Gift::new(kind, 2, 30),
        GiftKind::Book => Gift::new(kind, 3, 25),
    }
}

/// A small reference book. Maya, Theo and Lucy aren't in it.
fn book() -> Vec<AddressEntry> {
    vec![
        entry("Zoë May", "Tromsø", "1 Fjord Road"),
        entry("Sam", "Leeds", "7 Holly Lane"),
        entry("Sam", "Bury", "2 Mill Street"),
    ]
}

// --- The pattern --------------------------------------------------------------

#[test]
fn test_the_address_pattern_compiles() {
    let got = compile_pattern(ADDRESS_PATTERN);
    assert!(
        got.is_ok(),
        "ADDRESS_PATTERN should be a working regex. Got {:?}",
        got.err()
    );
}

#[test]
fn test_a_broken_pattern_is_an_error() {
    // An opening bracket with no closing one isn't a valid regex.
    let got = compile_pattern("(Road");
    assert!(
        got.is_err(),
        "'(Road' isn't a valid regex, so compile_pattern should give back an Err"
    );
}

// --- Reading letters ----------------------------------------------------------

#[test]
fn test_finds_a_road_in_a_letter() {
    let got = address_from_letter(MAYA_LETTER);
    assert_eq!(
        got,
        Ok("12 Elm Road".to_string()),
        "Maya's letter says 'We live at 12 Elm Road'. Got {got:?}"
    );
}

#[test]
fn test_finds_an_avenue_in_a_letter() {
    let got = address_from_letter(THEO_LETTER);
    assert_eq!(
        got,
        Ok("3 Oak Avenue".to_string()),
        "Theo's letter says 'My house is 3 Oak Avenue'. Got {got:?}"
    );
}

#[test]
fn test_finds_a_street_and_a_lane() {
    assert_eq!(
        address_from_letter("I live at 40 Station Street."),
        Ok("40 Station Street".to_string())
    );
    assert_eq!(
        address_from_letter("Come to 9 Holly Lane!"),
        Ok("9 Holly Lane".to_string())
    );
}

#[test]
fn test_numbers_that_are_not_addresses() {
    // Lucy's letter has numbers in it ("7 years old", "2 cold feet"),
    // but no address.
    let got = address_from_letter(LUCY_LETTER);
    assert_eq!(
        got,
        Err("no address found in the letter".to_string()),
        "Lucy's letter has numbers but no address. Got {got:?}"
    );
}

// --- Finding an address anywhere ----------------------------------------------

#[test]
fn test_the_book_comes_first() {
    // Sam's letter mentions a different address, but the book wins.
    let sam = child("Sam", "Bury", "We are visiting 5 Park Road this year.");
    let got = find_any_address(&book(), &sam);
    assert_eq!(
        got,
        Ok("2 Mill Street".to_string()),
        "Sam from Bury is in the reference book, so use the book's address. Got {got:?}"
    );
}

#[test]
fn test_falls_back_to_the_letter() {
    let maya = child("Maya", "Leeds", MAYA_LETTER);
    let got = find_any_address(&book(), &maya);
    assert_eq!(
        got,
        Ok("12 Elm Road".to_string()),
        "Maya isn't in the book, so use the address from her letter. Got {got:?}"
    );
}

#[test]
fn test_no_address_anywhere() {
    let lucy = child("Lucy", "Leeds", LUCY_LETTER);
    let got = find_any_address(&book(), &lucy);
    assert_eq!(
        got,
        Err("no address found in the letter".to_string()),
        "Lucy isn't in the book, and her letter has no address. Got {got:?}"
    );
}

// --- Planning ---------------------------------------------------------------

#[test]
fn test_plans_a_delivery_from_a_letter() {
    let present = Present::new(child("Theo", "Bury", THEO_LETTER), gift(GiftKind::Book));
    let got = plan_delivery(&present, &book());
    assert_eq!(
        got,
        Ok(Delivery {
            child: "Theo".to_string(),
            gift: GiftKind::Book,
            address: "3 Oak Avenue".to_string(),
        }),
        "Theo's book goes to 3 Oak Avenue, from his letter. Got {got:?}"
    );
}

#[test]
fn test_cannot_plan_without_an_address() {
    let present = Present::new(child("Lucy", "Leeds", LUCY_LETTER), gift(GiftKind::Socks));
    let got = plan_delivery(&present, &book());
    assert_eq!(
        got,
        Err("no address found in the letter".to_string()),
        "There's no address for Lucy, so the error should come back. Got {got:?}"
    );
}

fn everyone() -> Vec<Present> {
    vec![
        Present::new(child("Zoë May", "Tromsø", ""), gift(GiftKind::Teddy)),
        Present::new(child("Lucy", "Leeds", LUCY_LETTER), gift(GiftKind::Socks)),
        Present::new(child("Maya", "Leeds", MAYA_LETTER), gift(GiftKind::Teddy)),
    ]
}

#[test]
fn test_nobody_is_left_out() {
    let plan = plan_everyone(&everyone(), &book());
    assert_eq!(
        plan.deliveries,
        vec![
            Delivery {
                child: "Zoë May".to_string(),
                gift: GiftKind::Teddy,
                address: "1 Fjord Road".to_string(),
            },
            Delivery {
                child: "Maya".to_string(),
                gift: GiftKind::Teddy,
                address: "12 Elm Road".to_string(),
            },
        ],
        "Zoë May (from the book) and Maya (from her letter) can both be delivered to"
    );
    assert_eq!(
        plan.needs_checking,
        vec![NeedsChecking {
            child: "Lucy".to_string(),
            reason: "no address found in the letter".to_string(),
        }],
        "Lucy can't be delivered to yet, so she should be in needs_checking with the reason"
    );
}

#[test]
fn test_saves_the_plan_as_json() {
    let plan = plan_everyone(&everyone(), &book());
    let got = plan_json(&plan);
    assert_eq!(
        got,
        concat!(
            r#"{"deliveries":["#,
            r#"{"child":"Zoë May","gift":"Teddy","address":"1 Fjord Road"},"#,
            r#"{"child":"Maya","gift":"Teddy","address":"12 Elm Road"}],"#,
            r#""needs_checking":[{"child":"Lucy","reason":"no address found in the letter"}]}"#,
        ),
        "The JSON doesn't match. It should have both lists, in the same order as the presents"
    );
}

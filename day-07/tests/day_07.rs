//! Tests for Day 7. You don't need to change this file.
//! Run them with: cargo test -p day-07

use day_07::*;

const MAYA_LETTER: &str = include_str!("../data/letters/maya.txt");
const LUCY_LETTER: &str = include_str!("../data/letters/lucy.txt");
const ADAM_LETTER: &str = include_str!("../data/letters/adam.txt");

fn child(name: &str, town: &str, letter: &str) -> Child {
    Child {
        name: name.to_string(),
        town: town.to_string(),
        behaviour: Behaviour::Nice,
        letter: letter.to_string(),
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

fn book() -> Vec<AddressEntry> {
    vec![AddressEntry {
        name: "Zoë May".to_string(),
        town: "Tromsø".to_string(),
        address: "1 Fjord Road".to_string(),
    }]
}

fn no_address(child: &str) -> DeliveryError {
    DeliveryError::NoAddress {
        child: child.to_string(),
    }
}

fn adams_two_addresses() -> DeliveryError {
    DeliveryError::TwoAddresses {
        child: "Adam".to_string(),
        found: vec!["5 Oak Road".to_string(), "12 Elm Road".to_string()],
    }
}

/// This only compiles if `E` is a real Rust error type: one that
/// implements the standard `Error` trait. thiserror's `#[derive(Error)]`
/// does that for you.
fn is_a_proper_error<E: std::error::Error>(_: &E) {}

// --- The error type ---------------------------------------------------------

#[test]
fn test_delivery_error_is_a_proper_error() {
    // If this doesn't compile, add `thiserror::Error` to the derive line.
    is_a_proper_error(&no_address("Lucy"));
}

#[test]
fn test_no_address_message() {
    assert_eq!(
        no_address("Lucy").to_string(),
        "no address for Lucy in the book or their letter",
        "Check the #[error(...)] message on NoAddress"
    );
}

#[test]
fn test_two_addresses_message() {
    assert_eq!(
        adams_two_addresses().to_string(),
        r#"Adam's letter has more than one address: ["5 Oak Road", "12 Elm Road"]"#,
        "Check the #[error(...)] message on TwoAddresses"
    );
}

#[test]
fn test_actions() {
    assert_eq!(no_address("Lucy").action(), Action::CheckByHand);
    assert_eq!(adams_two_addresses().action(), Action::AskWhichAddress);
}

// --- The pattern ------------------------------------------------------------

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
fn test_a_broken_pattern_is_a_bug() {
    let error = match compile_pattern("(Road") {
        Ok(_) => panic!("'(Road' isn't a valid regex, so expected an error"),
        Err(error) => error,
    };
    assert!(
        matches!(error, DeliveryError::BadPattern(_)),
        "A broken pattern should be DeliveryError::BadPattern. Got {error:?}"
    );
    assert!(
        error
            .to_string()
            .starts_with("the address pattern is broken: "),
        "Check the #[error(...)] message on BadPattern. Got '{error}'"
    );
    assert_eq!(
        error.action(),
        Action::FixThePattern,
        "A broken pattern is a bug in our code, so Pip needs to fix it"
    );
}

// --- Reading letters --------------------------------------------------------

#[test]
fn test_one_address_in_a_letter() {
    let got = address_from_letter(&child("Maya", "Leeds", MAYA_LETTER));
    assert_eq!(
        got,
        Ok("12 Elm Road".to_string()),
        "Maya's letter has one address. Got {got:?}"
    );
}

#[test]
fn test_no_address_in_a_letter() {
    let got = address_from_letter(&child("Lucy", "Leeds", LUCY_LETTER));
    assert_eq!(
        got,
        Err(no_address("Lucy")),
        "Lucy's letter has no address. Got {got:?}"
    );
}

#[test]
fn test_two_addresses_in_a_letter() {
    let got = address_from_letter(&child("Adam", "Leeds", ADAM_LETTER));
    assert_eq!(
        got,
        Err(adams_two_addresses()),
        "Adam's letter mentions 5 Oak Road and 12 Elm Road. Got {got:?}"
    );
}

// --- Planning ---------------------------------------------------------------

#[test]
fn test_the_book_comes_first() {
    let zoe = child("Zoë May", "Tromsø", "");
    let got = find_any_address(&book(), &zoe);
    assert_eq!(got, Ok("1 Fjord Road".to_string()), "Got {got:?}");
}

#[test]
fn test_plans_a_delivery_from_a_letter() {
    let present = Present::new(child("Maya", "Leeds", MAYA_LETTER), gift(GiftKind::Teddy));
    let got = plan_delivery(&present, &book());
    assert_eq!(
        got,
        Ok(Delivery {
            child: "Maya".to_string(),
            gift: GiftKind::Teddy,
            address: "12 Elm Road".to_string(),
        }),
        "Got {got:?}"
    );
}

#[test]
fn test_plan_delivery_passes_the_error_back() {
    let present = Present::new(child("Adam", "Leeds", ADAM_LETTER), gift(GiftKind::Book));
    let got = plan_delivery(&present, &book());
    assert_eq!(got, Err(adams_two_addresses()), "Got {got:?}");
}

fn everyone() -> Vec<Present> {
    vec![
        Present::new(child("Zoë May", "Tromsø", ""), gift(GiftKind::Teddy)),
        Present::new(child("Lucy", "Leeds", LUCY_LETTER), gift(GiftKind::Socks)),
        Present::new(child("Adam", "Leeds", ADAM_LETTER), gift(GiftKind::Book)),
        Present::new(child("Maya", "Leeds", MAYA_LETTER), gift(GiftKind::Teddy)),
    ]
}

#[test]
fn test_every_problem_has_an_action() {
    let plan = plan_everyone(&everyone(), &book());
    assert_eq!(
        plan.deliveries.len(),
        2,
        "Zoë May and Maya can be delivered to"
    );
    assert_eq!(
        plan.needs_checking,
        vec![
            NeedsChecking {
                child: "Lucy".to_string(),
                reason: "no address for Lucy in the book or their letter".to_string(),
                action: Action::CheckByHand,
            },
            NeedsChecking {
                child: "Adam".to_string(),
                reason: r#"Adam's letter has more than one address: ["5 Oak Road", "12 Elm Road"]"#
                    .to_string(),
                action: Action::AskWhichAddress,
            },
        ],
        "Lucy and Adam need checking, each with a reason and an action"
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
            r#""needs_checking":["#,
            r#"{"child":"Lucy","reason":"no address for Lucy in the book or their letter","action":"CheckByHand"},"#,
            r#"{"child":"Adam","reason":"Adam's letter has more than one address: [\"5 Oak Road\", \"12 Elm Road\"]","action":"AskWhichAddress"}]}"#,
        ),
        "The JSON doesn't match"
    );
}

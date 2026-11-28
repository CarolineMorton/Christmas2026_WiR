//! Tests for Day 2. You don't need to change this file.
//! Run them with: cargo test -p day-02
//!
//! If you see "use of unresolved module or unlinked crate `serde`", you
//! haven't added serde yet. See "Your first crate" in the Day 2 README.

use day_02::*;

fn kit() -> Child {
    Child::new(
        "Kit",
        "Leeds",
        Behaviour::Complicated {
            reason: "bit their brother, but he started it".to_string(),
        },
    )
}

/// This only compiles if `T` can be turned into JSON (or anything else) by serde.
fn can_be_saved<T: serde::Serialize>(_: &T) {}

#[test]
fn test_makes_a_new_child() {
    let child = Child::new("Zoë May", "Tromsø", Behaviour::Nice);
    assert_eq!(
        child.name, "Zoë May",
        "The child's name should be 'Zoë May'"
    );
    assert_eq!(child.town, "Tromsø", "The child's town should be 'Tromsø'");
    assert_eq!(
        child.behaviour,
        Behaviour::Nice,
        "The child's behaviour should be Nice"
    );
}

#[test]
fn test_makes_a_record() {
    let child = Child::new("Zoë May", "Tromsø", Behaviour::Nice);
    let got = child.record();
    assert_eq!(
        got, "name: Zoë May, town: Tromsø",
        "Pip expected the Day 1 record 'name: Zoë May, town: Tromsø' but got '{got}'"
    );
}

#[test]
fn test_describes_nice() {
    let got = Behaviour::Nice.describe();
    assert_eq!(got, "nice", "Expected 'nice' but got '{got}'");
}

#[test]
fn test_describes_naughty() {
    let got = Behaviour::Naughty.describe();
    assert_eq!(got, "naughty", "Expected 'naughty' but got '{got}'");
}

#[test]
fn test_describes_complicated() {
    let got = kit().behaviour.describe();
    assert_eq!(
        got, "complicated: bit their brother, but he started it",
        "The reason should come after 'complicated: '. Got '{got}'"
    );
}

#[test]
fn test_nice_children_get_a_teddy() {
    let got = Child::new("Ada", "Oslo", Behaviour::Nice).gift();
    assert_eq!(
        got,
        Gift::Teddy,
        "Juniper's rule: nice means a teddy. Got {got:?}"
    );
}

#[test]
fn test_naughty_children_get_socks() {
    let got = Child::new("Sam", "Bury", Behaviour::Naughty).gift();
    assert_eq!(
        got,
        Gift::Socks,
        "Every child gets a gift. Naughty means socks. Got {got:?}"
    );
}

#[test]
fn test_complicated_children_get_a_book() {
    let got = kit().gift();
    assert_eq!(
        got,
        Gift::Book,
        "When it's complicated, it's a book. Got {got:?}"
    );
}

#[test]
fn test_a_child_can_be_saved() {
    // This test checks that you've added `Serialize` to `Child` (and so to
    // `Behaviour` too). If it doesn't compile, look at the derive lines.
    can_be_saved(&kit());
}

#[test]
fn test_saves_a_nice_child_as_json() {
    let got = Child::new("Zoë May", "Tromsø", Behaviour::Nice).to_json();
    assert_eq!(
        got, r#"{"name":"Zoë May","town":"Tromsø","behaviour":"Nice"}"#,
        "The JSON doesn't match. Check the fields are in the order name, town, behaviour"
    );
}

#[test]
fn test_saves_a_complicated_child_as_json() {
    let got = kit().to_json();
    assert_eq!(
        got,
        r#"{"name":"Kit","town":"Leeds","behaviour":{"Complicated":{"reason":"bit their brother, but he started it"}}}"#,
        "The JSON doesn't match. The reason should be saved along with Complicated"
    );
}

//! Tests for Day 8. You don't need to change this file.
//! Run them with: cargo test -p day-08

use std::collections::BTreeMap;

use day_08::*;

const ADDRESSES: &str = include_str!("../data/santa_reference_book_of_addresses.csv");
const CHIMNEYS: &str = include_str!("../data/chimney_record.csv");

fn child(name: &str, town: &str) -> Child {
    Child {
        name: name.to_string(),
        town: town.to_string(),
        behaviour: Behaviour::Nice,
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

fn present(name: &str, town: &str, kind: GiftKind) -> Present {
    Present::new(child(name, town), gift(kind))
}

fn book() -> AddressBook {
    load_address_book(ADDRESSES).expect("the address book should load")
}

fn chimneys() -> ChimneyRecord {
    load_chimneys(CHIMNEYS).expect("the chimney record should load")
}

fn key(name: &str, town: &str) -> (String, String) {
    (name.to_string(), town.to_string())
}

/// Everyone on the sleigh, in the order they were loaded. The towns are
/// all mixed up.
fn everyone() -> Vec<Present> {
    vec![
        present("Zoë May", "Tromsø", GiftKind::Teddy),
        present("Ada", "Leeds", GiftKind::Book),
        present("Sam", "Leeds", GiftKind::Teddy),
        present("Sam", "Bury", GiftKind::Socks),
        present("Kit", "Leeds", GiftKind::Socks),
        present("Siobhán", "Galway", GiftKind::Book),
        present("Élodie", "Lyon", GiftKind::Teddy),
        present("Maya", "Leeds", GiftKind::Teddy),
        present("Ivy", "Bury", GiftKind::Teddy),
    ]
}

// --- Loading the data into maps ---------------------------------------------

#[test]
fn test_loads_the_address_book() {
    let book = book();
    assert_eq!(book.len(), 8, "There are 8 addresses in the file");
    assert_eq!(
        book.get(&key("Zoë May", "Tromsø")),
        Some(&"1 Fjord Road".to_string()),
        "Zoë May from Tromsø lives at 1 Fjord Road"
    );
}

#[test]
fn test_the_two_sams_are_kept_apart() {
    let book = book();
    assert_eq!(
        book.get(&key("Sam", "Leeds")),
        Some(&"7 Holly Lane".to_string()),
        "Sam from Leeds lives at 7 Holly Lane"
    );
    assert_eq!(
        book.get(&key("Sam", "Bury")),
        Some(&"2 Mill Street".to_string()),
        "Sam from Bury lives at 2 Mill Street"
    );
}

#[test]
fn test_loads_the_chimney_record() {
    let chimneys = chimneys();
    assert_eq!(chimneys.len(), 7, "There are 7 rows in the chimney record");
    assert_eq!(
        chimneys.get("1 Fjord Road"),
        Some(&Some(40)),
        "1 Fjord Road has a 40 cm chimney"
    );
    assert_eq!(
        chimneys.get("4 Holly Lane"),
        Some(&None),
        "4 Holly Lane is in the record, with no chimney"
    );
}

// --- Looking things up ------------------------------------------------------

#[test]
fn test_finds_an_address() {
    let got = find_address(&book(), "Siobhán", "Galway");
    assert_eq!(got, Some("3 Harbour View".to_string()), "Got {got:?}");
}

#[test]
fn test_no_address_for_maya() {
    let got = find_address(&book(), "Maya", "Leeds");
    assert_eq!(got, None, "Maya isn't in the reference book. Got {got:?}");
}

#[test]
fn test_chimney_widths() {
    let chimneys = chimneys();
    assert_eq!(chimney_width(&chimneys, "7 Holly Lane"), Some(20));
    assert_eq!(
        chimney_width(&chimneys, "4 Holly Lane"),
        None,
        "4 Holly Lane has no chimney"
    );
    assert_eq!(
        chimney_width(&chimneys, "9 Holly Lane"),
        None,
        "9 Holly Lane isn't in the chimney record at all"
    );
}

#[test]
fn test_routes() {
    assert_eq!(
        route(&present("Ada", "Leeds", GiftKind::Book), Some(30)),
        Route::Chimney
    );
    assert_eq!(
        route(&present("Sam", "Leeds", GiftKind::Teddy), Some(20)),
        Route::FrontDoor,
        "A 30 cm teddy won't fit down a 20 cm chimney"
    );
    assert_eq!(
        route(&present("Ada", "Leeds", GiftKind::Socks), None),
        Route::FrontDoor,
        "No chimney means the front door"
    );
}

#[test]
fn test_plans_a_delivery() {
    let present = present("Sam", "Bury", GiftKind::Socks);
    let got = plan_delivery(&present, &book(), &chimneys());
    assert_eq!(
        got,
        Some(Delivery {
            child: "Sam".to_string(),
            town: "Bury".to_string(),
            gift: GiftKind::Socks,
            address: "2 Mill Street".to_string(),
            route: Route::Chimney,
        }),
        "Got {got:?}"
    );
}

#[test]
fn test_no_delivery_without_an_address() {
    let present = present("Maya", "Leeds", GiftKind::Teddy);
    let got = plan_delivery(&present, &book(), &chimneys());
    assert_eq!(got, None, "Maya isn't in the reference book. Got {got:?}");
}

// --- Counting by town -------------------------------------------------------

#[test]
fn test_counts_presents_by_town() {
    let got = count_by_town(&everyone());
    let expected = BTreeMap::from([
        ("Bury".to_string(), 2),
        ("Galway".to_string(), 1),
        ("Leeds".to_string(), 4),
        ("Lyon".to_string(), 1),
        ("Tromsø".to_string(), 1),
    ]);
    assert_eq!(got, expected);
}

#[test]
fn test_towns_come_out_in_order() {
    let counts = count_by_town(&everyone());
    let towns: Vec<&String> = counts.keys().collect();
    assert_eq!(
        towns,
        vec!["Bury", "Galway", "Leeds", "Lyon", "Tromsø"],
        "A BTreeMap keeps its keys in order, whatever order they went in"
    );
}

fn town_count(chimneys: usize, front_doors: usize, needs_checking: usize) -> TownCount {
    TownCount {
        chimneys,
        front_doors,
        needs_checking,
    }
}

#[test]
fn test_town_report() {
    let got = town_report(&everyone(), &book(), &chimneys());
    let expected = BTreeMap::from([
        ("Bury".to_string(), town_count(1, 1, 0)),
        ("Galway".to_string(), town_count(1, 0, 0)),
        ("Leeds".to_string(), town_count(0, 3, 1)),
        ("Lyon".to_string(), town_count(0, 1, 0)),
        ("Tromsø".to_string(), town_count(1, 0, 0)),
    ]);
    assert_eq!(
        got, expected,
        "Each town should count its chimneys, front doors, and children who need checking"
    );
}

#[test]
fn test_saves_the_report_as_json() {
    let report = town_report(&everyone(), &book(), &chimneys());
    let got = report_json(&report);
    assert_eq!(
        got,
        concat!(
            r#"{"Bury":{"chimneys":1,"front_doors":1,"needs_checking":0},"#,
            r#""Galway":{"chimneys":1,"front_doors":0,"needs_checking":0},"#,
            r#""Leeds":{"chimneys":0,"front_doors":3,"needs_checking":1},"#,
            r#""Lyon":{"chimneys":0,"front_doors":1,"needs_checking":0},"#,
            r#""Tromsø":{"chimneys":1,"front_doors":0,"needs_checking":0}}"#,
        ),
        "The JSON doesn't match"
    );
}

//! Tests for Day 5. You don't need to change this file.
//! Run them with: cargo test -p day-05

use day_05::*;

/// The text of the two data files. `include_str!` reads a file into the
/// program when it's compiled, so the tests always have the data to hand.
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

fn book() -> Vec<AddressEntry> {
    load_addresses(ADDRESSES)
}

fn records() -> Vec<ChimneyEntry> {
    load_chimneys(CHIMNEYS)
}

// --- Widths -----------------------------------------------------------------

#[test]
fn test_a_present_is_as_wide_as_its_gift() {
    let atlas = Present::new(child("Ada", "Leeds"), Gift::new(GiftKind::Book, 4, 35));
    let got = atlas.width();
    assert_eq!(
        got, 35,
        "Ada's atlas is 35 cm wide, so her present should be too. Got {got}"
    );
}

// --- Loading the data -------------------------------------------------------

#[test]
fn test_loads_the_address_book() {
    let book = book();
    assert_eq!(
        book.len(),
        7,
        "There are 7 addresses in the file (the header line doesn't count)"
    );
    assert_eq!(
        book[0],
        AddressEntry {
            name: "Zoë May".to_string(),
            town: "Tromsø".to_string(),
            address: "1 Fjord Road".to_string(),
        },
        "The first row should be Zoë May in Tromsø"
    );
}

#[test]
fn test_loads_the_chimney_record() {
    let records = records();
    assert_eq!(records.len(), 6, "There are 6 rows in the chimney record");
    assert_eq!(
        records[0],
        ChimneyEntry {
            address: "1 Fjord Road".to_string(),
            chimney_width_cm: Some(40),
        },
        "1 Fjord Road has a 40 cm chimney"
    );
}

#[test]
fn test_an_empty_width_means_no_chimney() {
    let records = load_chimneys("address,chimney_width_cm\n5 Elm Row,\n");
    assert_eq!(
        records,
        vec![ChimneyEntry {
            address: "5 Elm Row".to_string(),
            chimney_width_cm: None,
        }],
        "An empty width in the file should become None"
    );
}

// --- Looking things up ------------------------------------------------------

#[test]
fn test_finds_an_address() {
    let got = find_address(&book(), "Zoë May", "Tromsø");
    assert_eq!(
        got,
        Some("1 Fjord Road".to_string()),
        "Zoë May from Tromsø lives at 1 Fjord Road. Got {got:?}"
    );
}

#[test]
fn test_the_town_matters() {
    let book = book();
    assert_eq!(
        find_address(&book, "Sam", "Leeds"),
        Some("7 Holly Lane".to_string()),
        "Sam from Leeds lives at 7 Holly Lane"
    );
    assert_eq!(
        find_address(&book, "Sam", "Bury"),
        Some("2 Mill Street".to_string()),
        "Sam from Bury lives at 2 Mill Street"
    );
}

#[test]
fn test_no_address_found() {
    let got = find_address(&book(), "Maya", "Leeds");
    assert_eq!(
        got, None,
        "Maya isn't in the reference book, so expected None. Got {got:?}"
    );
}

#[test]
fn test_measures_a_chimney() {
    let got = chimney_width(&records(), "7 Holly Lane");
    assert_eq!(
        got,
        Some(20),
        "7 Holly Lane has a 20 cm chimney. Got {got:?}"
    );
}

#[test]
fn test_a_home_with_no_chimney() {
    let got = chimney_width(&records(), "4 Holly Lane");
    assert_eq!(
        got, None,
        "4 Holly Lane is in the record, but has no chimney. Got {got:?}"
    );
}

#[test]
fn test_a_home_missing_from_the_record() {
    let got = chimney_width(&records(), "9 Holly Lane");
    assert_eq!(
        got, None,
        "9 Holly Lane isn't in the chimney record at all. Got {got:?}"
    );
}

// --- Choosing a route -------------------------------------------------------

#[test]
fn test_down_a_wide_enough_chimney() {
    let got = route(&present("Zoë May", "Tromsø", GiftKind::Teddy), Some(40));
    assert_eq!(
        got,
        Route::Chimney,
        "A 30 cm teddy fits down a 40 cm chimney. Got {got:?}"
    );
}

#[test]
fn test_a_gift_exactly_as_wide_as_the_chimney() {
    let got = route(&present("Zoë May", "Tromsø", GiftKind::Teddy), Some(30));
    assert_eq!(
        got,
        Route::Chimney,
        "A 30 cm teddy just fits down a 30 cm chimney. Got {got:?}"
    );
}

#[test]
fn test_a_chimney_too_narrow() {
    let got = route(&present("Sam", "Leeds", GiftKind::Teddy), Some(20));
    assert_eq!(
        got,
        Route::FrontDoor,
        "A 30 cm teddy won't fit down a 20 cm chimney. Got {got:?}"
    );
}

#[test]
fn test_no_chimney_means_the_front_door() {
    let got = route(&present("Ada", "Leeds", GiftKind::Socks), None);
    assert_eq!(
        got,
        Route::FrontDoor,
        "With no chimney, even socks go through the front door. Got {got:?}"
    );
}

// --- Planning deliveries ----------------------------------------------------

#[test]
fn test_plans_a_chimney_delivery() {
    let present = present("Zoë May", "Tromsø", GiftKind::Teddy);
    let got = plan_delivery(&present, &book(), &records());
    assert_eq!(
        got,
        Some(Delivery {
            child: "Zoë May".to_string(),
            gift: GiftKind::Teddy,
            address: "1 Fjord Road".to_string(),
            route: Route::Chimney,
        }),
        "Zoë May's teddy goes down the chimney at 1 Fjord Road. Got {got:?}"
    );
}

#[test]
fn test_plans_a_front_door_delivery() {
    let present = present("Sam", "Leeds", GiftKind::Teddy);
    let got = plan_delivery(&present, &book(), &records());
    assert_eq!(
        got,
        Some(Delivery {
            child: "Sam".to_string(),
            gift: GiftKind::Teddy,
            address: "7 Holly Lane".to_string(),
            route: Route::FrontDoor,
        }),
        "Sam's chimney in Leeds is only 20 cm, so the teddy goes through the front door. Got {got:?}"
    );
}

#[test]
fn test_cannot_plan_without_an_address() {
    let present = present("Maya", "Leeds", GiftKind::Socks);
    let got = plan_delivery(&present, &book(), &records());
    assert_eq!(
        got, None,
        "Maya has no address, so there's no delivery. Got {got:?}"
    );
}

#[test]
fn test_saves_the_plan_as_json() {
    let presents = vec![
        present("Zoë May", "Tromsø", GiftKind::Teddy),
        present("Maya", "Leeds", GiftKind::Socks),
        present("Ada", "Leeds", GiftKind::Book),
    ];
    let got = delivery_plan_json(&presents, &book(), &records());
    assert_eq!(
        got,
        concat!(
            r#"[{"child":"Zoë May","gift":"Teddy","address":"1 Fjord Road","route":"Chimney"},"#,
            r#"{"child":"Ada","gift":"Book","address":"4 Holly Lane","route":"FrontDoor"}]"#,
        ),
        "Maya has no address, so only Zoë May's and Ada's deliveries should be in the plan"
    );
}

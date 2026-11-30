//! Tests for Day 10. You don't need to change this file.
//! Run them with: cargo test -p day-10

use day_10::*;

fn book(title: &str, weight_kg: u32) -> Book {
    Book {
        title: title.to_string(),
        weight_kg,
    }
}

fn matilda() -> Book {
    book("Matilda", 1)
}

fn momo() -> Book {
    book("Momo", 2)
}

fn fairy_tales() -> Book {
    book("The Complete Fairy Tales", 4)
}

// --- Part 1: generics -------------------------------------------------------

#[test]
fn test_total_weight_of_books() {
    let books = vec![matilda(), momo(), fairy_tales()];
    assert_eq!(total_weight(&books), 7, "1 + 2 + 4 = 7 kg");
}

#[test]
fn test_total_weight_works_for_any_gift() {
    assert_eq!(total_weight(&[Teddy, Teddy]), 4, "Two 2 kg teddies");
    assert_eq!(
        total_weight(&[Socks, Socks, Socks]),
        3,
        "Three pairs of socks"
    );
    let nothing: Vec<Socks> = Vec::new();
    assert_eq!(total_weight(&nothing), 0, "No gifts weigh nothing");
}

#[test]
fn test_heaviest() {
    let books = vec![momo(), fairy_tales(), matilda()];
    let got = heaviest(&books).map(|gift| gift.name());
    assert_eq!(
        got,
        Some("a book called The Complete Fairy Tales".to_string()),
        "The fairy tales weigh 4 kg"
    );
}

#[test]
fn test_heaviest_of_nothing() {
    let nothing: Vec<Teddy> = Vec::new();
    assert!(
        heaviest(&nothing).is_none(),
        "An empty list has no heaviest gift"
    );
}

#[test]
fn test_names() {
    assert_eq!(
        names(&[matilda(), momo()]),
        vec!["a book called Matilda", "a book called Momo"]
    );
    assert_eq!(names(&[Socks]), vec!["a pair of socks"]);
}

#[test]
fn test_a_sack_of_books() {
    let mut sack: Sack<Book> = Sack::new("Books for Leeds");
    sack.add(matilda());
    sack.add(momo());
    assert_eq!(sack.gifts.len(), 2, "There should be two books in the sack");
    assert_eq!(sack.weight(), 3, "1 + 2 = 3 kg");
}

#[test]
fn test_a_sack_of_teddies() {
    // The same `Sack`, the same methods, a different kind of gift.
    let mut sack: Sack<Teddy> = Sack::new("Teddies for Tromsø");
    sack.add(Teddy);
    sack.add(Teddy);
    sack.add(Teddy);
    assert_eq!(sack.weight(), 6, "Three 2 kg teddies");
}

// --- Part 2: lifetimes ------------------------------------------------------

const MAYA: &str = "Dear Santa,

Please may I have a kite. A red one.

Love, Maya from Leeds
";

const THEO: &str = "Dear Santa,

I would like a bike please.

Love, Theo from Bury


";

const SIOBHAN: &str = "Dear Santa,
A book would be lovely.
Siobhán from Galway";

const LUCY: &str = "Dear Santa,

I have been good for 364 days this year.

Love, Lucy
";

#[test]
fn test_sign_off_line() {
    assert_eq!(sign_off_line(MAYA), Some("Love, Maya from Leeds"));
    assert_eq!(
        sign_off_line(THEO),
        Some("Love, Theo from Bury"),
        "Skip the blank lines at the end"
    );
    assert_eq!(sign_off_line(""), None, "An empty letter has no sign-off");
}

#[test]
fn test_sign_off() {
    assert_eq!(
        sign_off(MAYA),
        Some(SignOff {
            name: "Maya",
            town: "Leeds"
        })
    );
    assert_eq!(
        sign_off(THEO),
        Some(SignOff {
            name: "Theo",
            town: "Bury"
        })
    );
}

#[test]
fn test_sign_off_without_love() {
    assert_eq!(
        sign_off(SIOBHAN),
        Some(SignOff {
            name: "Siobhán",
            town: "Galway"
        }),
        "Not everyone starts their sign-off with 'Love,'"
    );
}

#[test]
fn test_sign_off_without_a_town() {
    assert_eq!(sign_off(LUCY), None, "Lucy's sign-off has no town");
    assert_eq!(sign_off(""), None, "An empty letter has no sign-off");
}

#[test]
fn test_town_or() {
    assert_eq!(town_or(MAYA, "Unknown"), "Leeds");
    assert_eq!(town_or(LUCY, "Unknown"), "Unknown");
    assert_eq!(town_or("", "Nowhere"), "Nowhere");
}

#[test]
fn test_the_sign_off_points_into_the_letter() {
    // A `SignOff` doesn't hold a copy of the name: it points at the name
    // inside the letter. This checks that the name really is part of the
    // letter's text, not a new `String` somewhere else.
    let letter = String::from("Love, Kit from Leeds");
    let found = sign_off(&letter).expect("Kit's letter has a sign-off");

    let letter_start = letter.as_ptr() as usize;
    let letter_end = letter_start + letter.len();
    let name_start = found.name.as_ptr() as usize;
    assert!(
        letter_start <= name_start && name_start < letter_end,
        "The name should be borrowed from the letter"
    );
}

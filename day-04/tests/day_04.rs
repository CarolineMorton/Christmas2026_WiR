//! Tests for Day 4. You don't need to change this file.
//! Run them with: cargo test -p day-04

use day_04::*;

/// A Nice child from Leeds, so the tests don't have to write out every field.
fn child(name: &str) -> Child {
    Child {
        name: name.to_string(),
        town: "Leeds".to_string(),
        behaviour: Behaviour::Nice,
    }
}

fn present(name: &str, kind: GiftKind, weight_kg: u32) -> Present {
    Present::new(child(name), Gift::new(kind, weight_kg))
}

/// The children's names from a list of presents, so failures are easy to read.
fn names_of(presents: &[Present]) -> Vec<String> {
    presents.iter().map(|p| p.child.name.clone()).collect()
}

/// Clementine's sleigh with a teddy (2 kg), a book (3 kg) and socks (1 kg).
fn clementines_sleigh() -> Sleigh {
    let mut sleigh = Sleigh::new("Clementine", 10);
    sleigh.presents.push(present("Zoë May", GiftKind::Teddy, 2));
    sleigh.presents.push(present("Kit", GiftKind::Book, 3));
    sleigh.presents.push(present("Sam", GiftKind::Socks, 1));
    sleigh
}

#[test]
fn test_a_present_weighs_what_its_gift_weighs() {
    let atlas = present("Ada", GiftKind::Book, 4);
    let got = atlas.weight();
    assert_eq!(
        got, 4,
        "Ada's atlas weighs 4 kg, so her present should too. Got {got}"
    );
}

#[test]
fn test_weighs_the_sleigh() {
    let got = total_weight(&clementines_sleigh());
    assert_eq!(
        got, 6,
        "A teddy (2 kg), a book (3 kg) and socks (1 kg) weigh 6 kg. Got {got}"
    );
}

#[test]
fn test_an_empty_sleigh_weighs_nothing() {
    let got = total_weight(&Sleigh::new("Turnip", 10));
    assert_eq!(got, 0, "An empty sleigh should weigh 0 kg. Got {got}");
}

#[test]
fn test_lists_the_names() {
    let got = names(&clementines_sleigh());
    assert_eq!(
        got,
        vec!["Zoë May", "Kit", "Sam"],
        "Expected the names in the order they were loaded"
    );
}

#[test]
fn test_an_empty_sleigh_has_no_names() {
    let got = names(&Sleigh::new("Turnip", 10));
    assert!(got.is_empty(), "An empty sleigh has no names. Got {got:?}");
}

#[test]
fn test_counts_the_books() {
    let presents = vec![
        present("Zoë May", GiftKind::Teddy, 2),
        present("Kit", GiftKind::Book, 3),
        present("Ada", GiftKind::Book, 3),
    ];
    // `&presents` is a `&Vec<Present>`, and Rust happily turns it into the
    // `&[Present]` that `count_books` asks for.
    let got = count_books(&presents);
    assert_eq!(got, 2, "Kit and Ada have books, so expected 2. Got {got}");
}

#[test]
fn test_no_presents_means_no_books() {
    let got = count_books(&[]);
    assert_eq!(got, 0, "No presents means no books. Got {got}");
}

#[test]
fn test_a_present_that_fits() {
    let mut sleigh = Sleigh::new("Turnip", 5);
    sleigh.presents.push(present("Kit", GiftKind::Book, 3));
    assert!(
        fits(&sleigh, &present("Sam", GiftKind::Teddy, 2)),
        "3 kg on the sleigh plus a 2 kg teddy is exactly 5 kg, which is allowed"
    );
}

#[test]
fn test_a_present_that_does_not_fit() {
    let mut sleigh = Sleigh::new("Turnip", 5);
    sleigh.presents.push(present("Kit", GiftKind::Book, 3));
    assert!(
        !fits(&sleigh, &present("Ada", GiftKind::Book, 3)),
        "3 kg on the sleigh plus a 3 kg book is 6 kg, which is too much for Turnip's 5 kg"
    );
}

#[test]
fn test_sorts_heaviest_first() {
    let presents = vec![
        present("Ada", GiftKind::Socks, 1),
        present("Kit", GiftKind::Book, 3),
        present("Sam", GiftKind::Teddy, 2),
        present("Zoë May", GiftKind::Book, 3),
    ];
    let got = heaviest_first(presents);
    assert_eq!(
        names_of(&got),
        vec!["Kit", "Zoë May", "Sam", "Ada"],
        "Expected the books first (Kit before Zoë May, as they were), then the teddy, then the socks"
    );
}

#[test]
fn test_sorting_nothing_gives_nothing() {
    let got = heaviest_first(Vec::new());
    assert!(got.is_empty(), "Sorting no presents gives no presents");
}

#[test]
fn test_loads_heaviest_first() {
    let mut sleigh = Sleigh::new("Clementine", 10);
    let presents = vec![
        present("Ada", GiftKind::Socks, 1),
        present("Ben", GiftKind::Book, 3),
        present("Cat", GiftKind::Teddy, 2),
        present("Daniel", GiftKind::Book, 3),
        present("Eve", GiftKind::Book, 3),
        present("Fin", GiftKind::Teddy, 2),
    ];
    let left_over = load_heaviest_first(&mut sleigh, presents);

    assert_eq!(
        names_of(&sleigh.presents),
        vec!["Ben", "Daniel", "Eve", "Ada"],
        "The three books (9 kg) go on first. The teddies don't fit after that, \
         but Ada's socks (1 kg) still do"
    );
    assert_eq!(
        total_weight(&sleigh),
        10,
        "Clementine should be carrying exactly 10 kg"
    );
    assert_eq!(
        names_of(&left_over),
        vec!["Cat", "Fin"],
        "Cat's and Fin's teddies didn't fit, so they wait for the next trip"
    );
}

#[test]
fn test_counts_what_is_already_on_the_sleigh() {
    let mut sleigh = Sleigh::new("Turnip", 5);
    sleigh.presents.push(present("Kit", GiftKind::Book, 3));
    let left_over = load_heaviest_first(
        &mut sleigh,
        vec![
            present("Ada", GiftKind::Book, 3),
            present("Sam", GiftKind::Teddy, 2),
        ],
    );

    assert_eq!(
        names_of(&sleigh.presents),
        vec!["Kit", "Sam"],
        "Kit's book was already on (3 kg), so only Sam's teddy (2 kg) fits"
    );
    assert_eq!(names_of(&left_over), vec!["Ada"], "Ada's book didn't fit");
}

#[test]
fn test_everything_fits() {
    let mut sleigh = Sleigh::new("Clementine", 10);
    let left_over = load_heaviest_first(
        &mut sleigh,
        vec![
            present("Ada", GiftKind::Socks, 1),
            present("Kit", GiftKind::Book, 3),
        ],
    );
    assert_eq!(
        names_of(&sleigh.presents),
        vec!["Kit", "Ada"],
        "Both fit, heaviest first"
    );
    assert!(
        left_over.is_empty(),
        "Everything fitted, so nothing should be left over. Got {:?}",
        names_of(&left_over)
    );
}

#[test]
fn test_loads_the_pile() {
    let mut sleigh = Sleigh::new("Clementine", 100);
    let left_over = load_heaviest_first(&mut sleigh, pile());

    assert_eq!(
        total_weight(&sleigh),
        100,
        "Heaviest first, Clementine should be carrying exactly 100 kg"
    );
    assert_eq!(
        sleigh.presents.len(),
        34,
        "34 presents should fit on the sleigh"
    );
    assert_eq!(
        names(&sleigh)[0],
        "Freya",
        "Freya's giant teddy (5 kg) is the heaviest, so it goes on first"
    );
    assert_eq!(
        names_of(&left_over),
        vec![
            "Alice", "Daisy", "Lucy", "Maya", "Fin", "Emma", "Lena", "Quinn", "Wren", "Bea", "Hugo"
        ],
        "These 11 presents (13 kg) wait for the next trip, lightest last"
    );
}

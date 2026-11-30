//! Tests for Day 9. You don't need to change this file.
//! Run them with: cargo test -p day-09

use day_09::*;

fn red_kite() -> Kite {
    Kite {
        colour: "red".to_string(),
    }
}

fn matilda() -> Book {
    Book {
        title: "Matilda".to_string(),
    }
}

// --- Paper ------------------------------------------------------------------

#[test]
fn test_paper_can_be_printed() {
    assert_eq!(Paper::Plain.to_string(), "wrapped in plain paper");
    assert_eq!(Paper::Tissue.to_string(), "wrapped in tissue paper");
    assert_eq!(Paper::JustABow.to_string(), "with a bow on top");
}

// --- The gifts we already had -----------------------------------------------

#[test]
fn test_socks() {
    assert_eq!(Socks.name(), "a pair of socks");
    assert_eq!(Socks.weight_kg(), 1);
    assert_eq!(Socks.width_cm(), 10);
}

#[test]
fn test_book() {
    assert_eq!(matilda().name(), "a book called Matilda");
    assert_eq!(matilda().weight_kg(), 3);
    assert_eq!(matilda().width_cm(), 25);
}

#[test]
fn test_teddy() {
    assert_eq!(Teddy.name(), "a teddy");
    assert_eq!(Teddy.weight_kg(), 2);
    assert_eq!(Teddy.width_cm(), 30);
}

// --- Default methods --------------------------------------------------------

#[test]
fn test_most_gifts_use_plain_paper() {
    assert_eq!(
        Socks.paper(),
        Paper::Plain,
        "Socks should use the default paper"
    );
    assert_eq!(
        matilda().paper(),
        Paper::Plain,
        "A book should use the default paper"
    );
}

#[test]
fn test_a_teddy_goes_in_tissue_paper() {
    assert_eq!(
        Teddy.paper(),
        Paper::Tissue,
        "Teddy should override paper() so its fur doesn't get squashed"
    );
}

#[test]
fn test_labels() {
    assert_eq!(
        matilda().label(),
        "a book called Matilda, wrapped in plain paper"
    );
    assert_eq!(
        Teddy.label(),
        "a teddy, wrapped in tissue paper",
        "The default label() should use the teddy's own paper()"
    );
}

// --- New gifts --------------------------------------------------------------

#[test]
fn test_kite() {
    let kite = red_kite();
    assert_eq!(kite.name(), "a red kite");
    assert_eq!(kite.weight_kg(), 1);
    assert_eq!(kite.width_cm(), 80);
    assert_eq!(kite.label(), "a red kite, wrapped in plain paper");
}

#[test]
fn test_bike() {
    assert_eq!(Bike.name(), "a bike");
    assert_eq!(Bike.weight_kg(), 12);
    assert_eq!(Bike.width_cm(), 150);
    assert_eq!(
        Bike.label(),
        "a bike, with a bow on top",
        "Nobody can wrap a bike, so Bike should override paper()"
    );
}

// --- A sack of different gifts ----------------------------------------------

fn sack() -> Vec<Present> {
    vec![
        Present::new("Maya", Box::new(red_kite())),
        Present::new("Theo", Box::new(Bike)),
        Present::new("Zoë May", Box::new(Teddy)),
        Present::new("Ada", Box::new(matilda())),
        Present::new("Kit", Box::new(Socks)),
    ]
}

#[test]
fn test_gift_tags() {
    let tags: Vec<String> = sack().iter().map(gift_tag).collect();
    assert_eq!(
        tags,
        vec![
            "For Maya: a red kite, wrapped in plain paper",
            "For Theo: a bike, with a bow on top",
            "For Zoë May: a teddy, wrapped in tissue paper",
            "For Ada: a book called Matilda, wrapped in plain paper",
            "For Kit: a pair of socks, wrapped in plain paper",
        ]
    );
}

fn names(presents: &[Present]) -> Vec<&str> {
    presents
        .iter()
        .map(|present| present.child.as_str())
        .collect()
}

// --- Loading the sleigh -----------------------------------------------------

#[test]
fn test_total_weight() {
    let mut sleigh = Sleigh::new("Clementine", 100);
    assert_eq!(total_weight(&sleigh), 0, "An empty sleigh weighs nothing");
    sleigh.presents = sack();
    assert_eq!(total_weight(&sleigh), 19, "1 + 12 + 2 + 3 + 1 = 19 kg");
}

#[test]
fn test_loads_the_sleigh_heaviest_first() {
    let mut sleigh = Sleigh::new("Clementine", 16);
    let left_over = load_heaviest_first(&mut sleigh, sack());
    assert_eq!(
        names(&sleigh.presents),
        vec!["Theo", "Ada", "Maya"],
        "The bike (12 kg), the book (3 kg) and the kite (1 kg) make 16 kg"
    );
    assert_eq!(
        names(&left_over),
        vec!["Zoë May", "Kit"],
        "The teddy (2 kg) and the socks (1 kg) don't fit"
    );
    assert_eq!(total_weight(&sleigh), 16);
}

#[test]
fn test_fits_down_chimney() {
    assert!(
        fits_down_chimney(&Socks, 20),
        "Socks fit down a 20 cm chimney"
    );
    assert!(
        !fits_down_chimney(&red_kite(), 40),
        "An 80 cm kite won't fit down a 40 cm chimney"
    );
    // A gift from the sack works too: `&*` turns a `Box<dyn Wrappable>`
    // into a `&dyn Wrappable`.
    let theo = Present::new("Theo", Box::new(Bike));
    assert!(
        !fits_down_chimney(&*theo.gift, 40),
        "A bike won't fit down any chimney"
    );
}

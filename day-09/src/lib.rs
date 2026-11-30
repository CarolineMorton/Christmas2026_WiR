//! Day 9: Everything Must Be Wrapped
//!
//! Until today, `Gift` was an enum, with a fixed list of gifts. Today every
//! gift is its own type, and what they have in common is a trait:
//! `Wrappable`.
//!
//! The tests won't compile until you've added `Kite` and `Bike` (see Tasks in
//! the Day 9 README). Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-09
//! ```

use std::fmt;

/// How a gift is wrapped.
#[derive(Debug, Clone, PartialEq)]
pub enum Paper {
    Plain,
    Tissue,
    JustABow,
}

/// `Display` is the trait behind `{}` and `.to_string()`.
///
/// TODO: write the words for each kind of paper:
///
/// - `Plain`: `wrapped in plain paper`
/// - `Tissue`: `wrapped in tissue paper`
/// - `JustABow`: `with a bow on top`
impl fmt::Display for Paper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // `write!` works like `format!`, but writes into `f`.
        write!(f, "TODO: the words for {self:?}")
    }
}

/// Anything the Workshop can wrap and deliver.
pub trait Wrappable {
    /// What it is, like `a teddy` or `a red kite`.
    fn name(&self) -> String;

    /// How heavy it is, in kilograms.
    fn weight_kg(&self) -> u32;

    /// How wide it is, in centimetres.
    fn width_cm(&self) -> u32;

    /// How it's wrapped.
    ///
    /// TODO: most gifts are wrapped in plain paper, so make that the
    /// default.
    fn paper(&self) -> Paper {
        todo!("the default paper")
    }

    /// Its name and how it's wrapped, like
    /// `a red kite, wrapped in plain paper`.
    ///
    /// TODO: build this from `self.name()` and `self.paper()`.
    fn label(&self) -> String {
        todo!("the default label")
    }
}

/// A pair of socks.
pub struct Socks;

/// A teddy bear.
pub struct Teddy;

/// A book, with its title.
pub struct Book {
    pub title: String,
}

// TODO: add `Kite` and `Bike` here.

/// Socks: `a pair of socks`, 1 kg, 10 cm wide.
impl Wrappable for Socks {
    fn name(&self) -> String {
        todo!("the name of a pair of socks")
    }

    fn weight_kg(&self) -> u32 {
        todo!("the weight of a pair of socks")
    }

    fn width_cm(&self) -> u32 {
        todo!("the width of a pair of socks")
    }
}

/// A book: `a book called <title>`, 3 kg, 25 cm wide.
impl Wrappable for Book {
    fn name(&self) -> String {
        todo!("the name of a book called {}", self.title)
    }

    fn weight_kg(&self) -> u32 {
        todo!("the weight of a book")
    }

    fn width_cm(&self) -> u32 {
        todo!("the width of a book")
    }
}

/// A teddy: `a teddy`, 2 kg, 30 cm wide.
///
/// TODO: a teddy goes in tissue paper, so its fur doesn't get squashed.
/// Override `paper` here.
impl Wrappable for Teddy {
    fn name(&self) -> String {
        todo!("the name of a teddy")
    }

    fn weight_kg(&self) -> u32 {
        todo!("the weight of a teddy")
    }

    fn width_cm(&self) -> u32 {
        todo!("the width of a teddy")
    }
}

// TODO: implement `Wrappable` for `Kite` and `Bike` here.

/// One present: who it's for, and the gift. The gift can be anything
/// that's `Wrappable`.
pub struct Present {
    pub child: String,
    pub gift: Box<dyn Wrappable>,
}

impl Present {
    /// Make a present for a child. (Already written for you.)
    pub fn new(child: &str, gift: Box<dyn Wrappable>) -> Present {
        Present {
            child: child.to_string(),
            gift,
        }
    }
}

/// The tag for a present, like
/// `For Maya: a red kite, wrapped in plain paper`.
pub fn gift_tag(present: &Present) -> String {
    todo!("write the tag for {}'s present", present.child)
}

/// A sleigh, the reindeer pulling it, the most they can pull, and every
/// present loaded onto it. The same as Day 4.
pub struct Sleigh {
    pub reindeer: String,
    pub max_kg: u32,
    pub presents: Vec<Present>,
}

impl Sleigh {
    /// Get an empty sleigh ready for a reindeer. (Already written for you.)
    pub fn new(reindeer: &str, max_kg: u32) -> Sleigh {
        Sleigh {
            reindeer: reindeer.to_string(),
            max_kg,
            presents: Vec::new(),
        }
    }
}

/// The total weight of every present on the sleigh, in kilograms.
pub fn total_weight(sleigh: &Sleigh) -> u32 {
    todo!("weigh {}'s sleigh", sleigh.reindeer)
}

/// Load the sleigh, heaviest first, and return the presents that didn't
/// fit, in the order you tried them. The same as Day 4.
///
/// A present fits if the sleigh's total weight plus the present's weight is
/// no more than `max_kg`. Presents that weigh the same should stay in the
/// order they were in.
pub fn load_heaviest_first(sleigh: &mut Sleigh, presents: Vec<Present>) -> Vec<Present> {
    todo!(
        "load {} presents onto {}'s sleigh",
        presents.len(),
        sleigh.reindeer
    )
}

/// Will this gift fit down a chimney this wide?
pub fn fits_down_chimney(gift: &dyn Wrappable, chimney_width_cm: u32) -> bool {
    todo!(
        "does a {} cm gift fit down a {chimney_width_cm} cm chimney?",
        gift.width_cm()
    )
}

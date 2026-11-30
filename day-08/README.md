# Day 8: Counting Chimneys

_Topic: `HashMap` and `BTreeMap`_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Every child is in the manifest, and every problem comes with a reason and an action._

Juniper, the Head Elf of Deliveries, had a map of the world pinned to the wall, and a pencil behind each ear.

"I need to know how many presents are going to each town," they said. "How many go down a chimney, how many go through the front door, and how many children we're still checking. Town by town, in order, so the reindeer can plan the route."

Pip started typing. For every present, find the child in the reference book. Then find their address in the chimney record. Then add them to the right town.

"How long does that take?" asked Bramble, the elder elf, looking over Pip's shoulder.

"Every time I look someone up, I go through the whole book from the top," said Pip. "It's fine for nine children."

"There are rather more than nine children," said Bramble.

Juniper took one pencil from behind their ear and tapped the reference book. "Then stop reading it from the top. Look people up by name."

## Today you'll learn

- What a `HashMap` is, and why looking things up in one is quick
- How to put things into a map, and get them out again with `get`
- What a `BTreeMap` is, and why you'd want one
- How to count things with the **entry API**

## The pipeline

```text
… ──Day 6/7──▶ manifest ──Day 8──▶ town report (JSON)
                                     Bury:    1 chimney, 1 front door
                                     Galway:  1 chimney
                                     Leeds:   3 front doors, 1 to check
                                     …
```

The data is the same as Day 5's, with one more child: Ivy, in Bury. Maya isn't in the reference book, so she'll be one of the children who needs checking.

## `HashMap`: look things up by key

On Days 5 to 7, the reference book was a `Vec<AddressEntry>`, and finding someone meant `find`, which checks every entry from the start until it finds a match. That's fine for nine children, but not for every child in the world.

A [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) stores **values** under **keys**. You give it a key, and it goes (more or less) straight to the value, however big the map is.

In this example, we are looking up how heavy of sleigh each reindeer can pull. The key is the reindeer's name, and the value is the weight they can pull.

```rust
use std::collections::HashMap;

let mut can_pull: HashMap<String, u32> = HashMap::new();
can_pull.insert("Clementine".to_string(), 100);
can_pull.insert("Turnip".to_string(), 40);

let turnip = can_pull.get("Turnip");     // Some(&40)
let rudolph = can_pull.get("Rudolph");   // None
```

`get` gives back an `Option`, because the key might not be there. It's an `Option<&u32>`, a reference to the value inside the map, rather than the value itself. If you need your own copy, `.cloned()` (or `.copied()` for a number) turns `Option<&T>` into `Option<T>`.

If you `insert` a key that's already there, the new value replaces the old one, because a map can only hold one value for each key.

### Choosing the key

In the reference book, there are two children called Sam: one in Leeds and one in Bury. If the key were just the name, the second Sam would replace the first, so today the key is a pair, the name **and** the town:

```rust
pub type AddressBook = HashMap<(String, String), String>;
```

(A `type` like this is a shorter name for a longer type, so you don't have to write `HashMap<(String, String), String>` out every time.)

## `BTreeMap`: keys in order

Try this a few times:

```rust
let mut counts = HashMap::new();
for town in ["Tromsø", "Leeds", "Bury", "Galway", "Lyon"] {
    counts.insert(town, 1);
}
println!("{counts:?}");
```

When we ran it three times, we got:

```text
{"Galway": 1, "Tromsø": 1, "Leeds": 1, "Bury": 1, "Lyon": 1}
{"Lyon": 1, "Galway": 1, "Tromsø": 1, "Leeds": 1, "Bury": 1}
{"Galway": 1, "Lyon": 1, "Tromsø": 1, "Leeds": 1, "Bury": 1}
```

A `HashMap` doesn't keep its keys in any order, and the order can change every time you run the program. That's fine for looking things up, but no good for a report that a person (or a test) needs to read.

A [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) works almost exactly like a `HashMap`, with the same `insert` and `get`, but it always keeps its keys sorted. Whether you loop over it, print it or save it as JSON, Bury always comes before Galway.

|               | `HashMap`                                 | `BTreeMap`                        |
| ------------- | ----------------------------------------- | --------------------------------- |
| Order of keys | No order, and it can change               | Always sorted                     |
| Good for      | Looking things up                         | Reports, and anything people read |
| Today         | The reference book and the chimney record | The town report                   |

## Counting with the entry API

To count presents by town, you need to say: "if this town is already in the map, add one to its count. If it isn't, put it in with a count of 0 first, then add one." That's what the [entry API](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html) is for.

[`entry`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.entry) finds the place in the map for a key, whether or not the key is there yet. The methods on what it gives back let you put a value in if there isn't one, and they give you a `&mut` to the value either way, so you can change it in place. To change the value a `&mut` points at, rather than the reference itself, put a `*` in front of it. If you forget, Rust will tell you.

`TownCount` derives `Default`, so a new one has every number at `0`. Have a look at which of the `Entry` methods makes use of that.

## Tasks

csv, serde and serde_json are already added, so you only need to make the tests in `tests/day_08.rs` pass. Each function in `src/lib.rs` has a `todo!()` and a doc comment saying what it's for. Most of them do the same jobs as on Day 5, but with the reference book and the chimney record in `HashMap`s instead of `Vec`s. The last few count presents by town.

When you're done, look at the JSON the last test expects. The presents went on the sleigh in a jumble of towns, and the report comes out Bury, Galway, Leeds, Lyon, Tromsø, every time.

## Note

It is at this point in the project that I am expecting there to be quite a bit of variation in how people implement the tasks. Different approaches to handling the `HashMap`s, `Option`s, and `Result`s are all valid, as long as the final behavior matches the tests.

## Resources

- [The Rust Book, 8.3: Storing Keys with Associated Values in Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
- [std docs: `HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
- [std docs: `BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
- [std docs: which collection should I use?](https://doc.rust-lang.org/std/collections/index.html#when-should-you-use-which-collection)
- [Rust by Example: HashMap](https://doc.rust-lang.org/rust-by-example/std/hash.html)

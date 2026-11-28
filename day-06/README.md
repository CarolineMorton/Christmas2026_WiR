# Day 6: The Manifest

_Topic: `Result` and the `?` operator_

## The story so far

_Previously: the Workshop is rebuilding its cocoa-soaked delivery system in Rust. Pip has a delivery plan, and every present knows whether it's going down the chimney or through the front door._

Juniper, the Head Elf of Deliveries, read the delivery plan twice. "Where's Maya?"

Pip checked, and Maya wasn't in it. Neither were Theo or Lucy.

"They weren't in the Reference Book," said Pip. "So `plan_delivery` gave back `None`, and they just... dropped off the list."

"Nobody drops off the list," said Juniper. "If we can't find an address, we need to know _why_, and someone needs to do something about it."

Bramble looked up from their tea. "Their letters," they said. "Children always put their address in the letter. Well, nearly always."

So Pip went back to the letters, the same ones they'd tidied up on Day 1, and started looking for anything that looked like an address.

## Today you'll learn

- What `Result` is, and how it's different from `Option`
- How to use `?` to pass an error back up to whoever asked
- How to make an error fit, so you can use `?` on it
- How to find patterns in text with the [regex](https://docs.rs/regex) crate

## The pipeline

```text
… ──Day 4──▶ loaded sleigh ──Day 6──▶ find the address ──▶ in the Reference Book? ──yes──▶ delivery
                                                                  │
                                                                  no
                                                                  ▼
                                                    in the child's letter? ──yes──▶ delivery
                                                                  │
                                                                  no
                                                                  ▼
                                                    needs checking, with the reason why
```

On Day 5, a child with no address disappeared from the plan. Today, every child ends up in the manifest: either with a delivery, or in a list for Bramble to check by hand, with the reason.

There's something new on `Child` today: `letter`, the text of the letter they wrote. Three of those letters are in `data/letters/`, so have a look at them before you start.

## `Result`

On Day 5, an `Option` told you whether a value was there. Sometimes that isn't enough, and you also need to know **why** something failed. That's what `Result` is for:

```rust
pub enum Result<T, E> {
    Ok(T),    // success, holding the value
    Err(E),   // failure, holding the error
}
```

You've already seen `Result`. On Day 2, `serde_json::to_string` gave back a `Result`, and on Day 5, so did each row of the CSV file. Both times, we used `.unwrap()` or `.expect()` and said "we'll handle errors properly on Day 6". Today is Day 6!

Today every error is a `String` saying what went wrong, so our functions give back `Result<Something, String>`. (Bramble has opinions about that, and you'll hear them tomorrow.)

You handle a `Result` with `match`, just like `Option`:

```rust
match "40".parse::<u32>() { // This tries to parse the string as a u32
    Ok(width) => println!("The chimney is {width} cm wide"), // prints if it works
    Err(error) => println!("That's not a width: {error}"), // prints an error if it fails
}
```

## The `?` operator

On Day 5, `plan_delivery` had something like this:

```rust
let address = match find_address(book, name, town) {
    Some(address) => address,
    None => return None,
};
```

This comes up so often that Rust gives it a single character, `?` - what we call the **question mark operator**.

```rust
let address = find_address(book, name, town)?;
```

`?` means: **if this is `Ok`, take the value out and carry on. If it's `Err`, stop right here and return that error.** On an `Option`, it does the same thing with `Some` and `None`.

Two rules:

1. You can only use `?` inside a function that itself returns a `Result` (or an `Option`).
2. The error has to be the same type as the one your function returns. Today that's always a `String`. We will be looking at ways to convert errors to the right type later.

### Making errors fit

Sometimes the thing you want to use `?` on doesn't quite fit. It might be a `Result` with a different kind of error from yours (the regex crate has its own error type, not a `String`), or an `Option` when your function returns a `Result`.

`Result` and `Option` both have methods for turning one into the other. Have a look through the [`Result` docs](https://doc.rust-lang.org/std/result/enum.Result.html) and the [`Option` docs](https://doc.rust-lang.org/std/option/enum.Option.html).

## Another crate: regex

A **regular expression** (or **regex**) is a pattern for finding bits of text. Rust's standard library doesn't include regex, so we use the [regex](https://docs.rs/regex) crate. Add it the same way as on Day 2:

```sh
cargo add -p day-06 regex
```

Until you do, you'll see `unresolved import regex`, along with a hint that tells you to do exactly this.

Then, as on Day 5, read the docs. Start with the [front page of docs.rs/regex](https://docs.rs/regex), which has lots of short examples. You'll want:

- [`Regex::new`](https://docs.rs/regex/latest/regex/struct.Regex.html#method.new), which turns a pattern into a `Regex`. A pattern can be broken (like `"(Road"`, with no closing bracket), so this gives back a `Result`.
- [`Regex::find`](https://docs.rs/regex/latest/regex/struct.Regex.html#method.find), which finds the first match in some text. There might not be one, so this gives back an `Option`.
- The [syntax guide](https://docs.rs/regex/latest/regex/#syntax), for writing the pattern itself.

Regex patterns use a lot of backslashes, so write them as a **raw string**: `r"\d+"`. In a raw string, a backslash is just a backslash.

To write and test your pattern, use [regex101.com](https://regex101.com) (choose the **Rust** flavour on the left). It explains each part of the pattern as you type it. This is one place where I do recommend that you use AI assistance if needed - writing regex expressions by hand can be tricky and take a long time, so using AI can save effort.

## Tasks

Add the regex crate, then make the tests in `tests/day_06.rs` pass. Each function in `src/lib.rs` has a `todo!()` and a doc comment saying what it's for, and `ADDRESS_PATTERN` is waiting for your pattern. Watch out for Lucy's letter: it has numbers in it, but no address.

When you're done, look at the JSON the last test expects. Maya is in the deliveries with the address from her letter, and Lucy is in `needs_checking` with the reason. A good outcome is that no child has been missed out, or forgotten about.

## Resources

- [The Rust Book, 9.2: Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Rust by Example: the `?` operator](https://doc.rust-lang.org/rust-by-example/std/result/question_mark.html)
- [std docs: `Result`](https://doc.rust-lang.org/std/result/enum.Result.html)
- [docs.rs/regex](https://docs.rs/regex)
- [regex101.com](https://regex101.com), for trying out patterns
- [How tests work](../day-01/README.md#how-tests-work), a refresher from Day 1

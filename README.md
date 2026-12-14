# Student Information Management System

A Rust terminal app for adding, listing and finding students. Records stay in memory until you exit. Use fictional data for practice.

## Run

Install stable Rust and Cargo from https://rustup.rs and open a terminal in this folder.

```sh
cargo run
```

Run `cargo test` to check a full menu session, including invalid input.

## Demo

1. Choose 2 to show the empty list.
2. Choose 1. Enter Ana Lee, A001 and BSIT on separate lines. Add Ben, 002 and BSCS the same way.
3. Choose 2 to display both. Choose 3 and enter a001. Only Ana appears. Searching for 2 will not match 002.
4. Try adding another student with ID A001. The program rejects the duplicate. Blank fields prompt again.
5. Choose 4 to exit.

## Explain the code

In `src/main.rs`, each Student groups three strings. Keeping IDs as text preserves leading zeros. The menu loop uses match to select a function. Adding needs mutable access to the vector so it can push a record. Searching borrows the list and returns Some with a reference to a match or None. The lifetime 'a ties that reference to the list. The same search checks duplicates and ignores ASCII letter case.

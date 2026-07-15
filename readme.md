# Unit Converter (CLI)

A simple command-line unit converter written in Rust

## What it does

Converts between:
- Celsius ↔ Fahrenheit
- Kilometers ↔ Miles
- Kilograms ↔ Lbs

Pick an option from the menu, enter a number, and get both directions of the conversion printed back.

## Project structure

```
src/
├── main.rs      # menu loop, conversion logic, struct/enum dispatch
└── helper.rs     # small utilities (e.g. clearing the terminal)
```

Kept to two files on purpose — the project is small enough that further module splitting would've added ceremony without adding clarity.

## How it works

- A `Conversion` struct holds the display info for a conversion type (title, unit labels) plus a `ConversionOptions` enum tag.
- A single `conversion()` function handles the shared UI loop (prompt, parse, validate, retry) for **all three** conversion types — the enum tag decides which math function (`c_f`, `km_ml`, `kg_lbs`) actually runs.
- Invalid input (non-numeric, bad menu choice) loops the user back instead of crashing the program.

## Notes to future me

- Struct fields use `&'static str` intentionally — every value passed in is a string literal known at compile time, so there's no need to own (`String`) or generically borrow (`&'a str`) here.
- The ASCII border generator uses `.len()` (byte length), which slightly overshoots on titles containing multi-byte characters like `↔`. Known, and left as-is — cosmetic, not a bug worth chasing for this project.
- No recursion into `main()` for "return to menu" flows — `conversion()` uses `continue`/`break` on its own loop and lets control fall back naturally instead of stacking call frames.

## Running it

```bash
cargo run
```

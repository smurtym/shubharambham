# cal-gen

Generate a Telugu panchang calendar as a single HTML file with one table per month. The current settings generate **2027 for Hyderabad, India**.

## Run

Use a Rust toolchain with Cargo that supports the 2024 edition. Starting at the repository root, run the following commands.

```sh
cd cal-gen
cargo run --locked
```

Open [ui/calendar.html](../ui/calendar.html) in a browser. The page uses Noto Sans Telugu when available.

**Each run overwrites the existing calendar.** Run from the `cal-gen` directory because the program resolves `../ui/calendar.html` relative to your working directory. Running from the repository root targets a different location.

## Change the year or city

The generator reads its settings from [src/main.rs](src/main.rs) and takes no command-line options.

1. Set `year` near the start of `main()`.
2. For a different city, update `lat`, `lon`, `city_name` and `tz` together. The file includes commented examples for Penang and Eluru. Keep only one city block active.
3. Run `cargo run --locked` again from `cal-gen` and refresh the browser.

# color-helper

Easy ANSI colors and styles for console output in Rust.

## Install

```toml
[dependencies]
color-helper = "0.1.10"
```

## Quick start

```rust
use color_helper::*;

fn main() {
    println!("{}", red("Error!"));
    println!("{}", green("Success!"));
    println!("{}", bold("Bold text"));
}
```

## What it does

- 16 named colors plus true RGB.
- Background colors.
- Text styles: bold, dim, italic, underline, blink, reverse, hidden, strike.
- Short helpers like `red`, `green`, `bold`, `underline`, `blink`, `reverse`, `hidden`.
- `paint_rgb` / `paint_bg_rgb` for true-color output.
- `paint_styles` to combine several styles in one sequence.
- `strip_ansi` to remove color codes from a string (useful for logs or tests).
- Your own colors from hex strings with `Color::from_hex` and `PaintExt`.

## Custom colors from hex

```rust
use color_helper::{Color, PaintExt, paint};

fn main() -> Result<(), String> {
    let brand = Color::from_hex("#6a5acd")?;
    println!("{}", paint("Brand color", brand));
    println!("{}", "white text".color("#ffffff")?);
    println!("{}", "red background".bg_color("FF0000")?);
    println!("{}", "short form".color("#0f0")?);
    Ok(())
}
```

`Color::from_hex` accepts `#FFF`, `FFF`, `#FFFFFF` and `FFFFFF`. A three-digit
value repeats each digit, so `#0f0` means `#00ff00`. Invalid strings return an
`Err(String)` that explains the problem. The `.color()` and `.bg_color()` methods
come from the `PaintExt` trait, so import it before using them.

Run the example with `cargo run --example custom_colors`.

## Security helpers

```rust
use color_helper::*;

let hash = sha256_hex(b"secret");
assert!(sha256_verify(b"secret", &hash));
let clean = sanitize("\x1b[31muser text\x1b[0m");
```

`sha1_hex`, `sha256_hex`, `sha1_verify`, `sha256_verify` and `secure_eq` are
available in every crate. `sanitize` removes escape sequences and control
characters from untrusted text before printing it.

## Works with input-helper

```rust
use input_helper::*;
use color_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("{}", green(&format!("Hello, {}!", name)));
}
```

## Authors

Milsidie & Sinvides

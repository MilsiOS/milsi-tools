# color-helper

Easy ANSI colors and styles for console output in Rust.

## Install

```toml
[dependencies]
color-helper = "0.1.6"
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

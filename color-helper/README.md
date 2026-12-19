# color-helper

Easy ANSI colors and styles for console output in Rust.

## Install

```toml
[dependencies]
color-helper = "0.1.4"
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
- Short helpers like `red`, `green`, `bold`, `underline`.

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

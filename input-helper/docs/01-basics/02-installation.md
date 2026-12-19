# Installation

This page shows how to add input-helper to your project.

## With Cargo

Run this command in your project folder:

```
cargo add input-helper
```

## Or edit Cargo.toml by hand

Add this line under `[dependencies]`:

```toml
input-helper = "0.2.0"
```

## Check that it works

Add this to your `main.rs`:

```rust
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("Hello, {}!", name);
}
```

Run your program with `cargo run`. If it asks for your name, everything is ready.

## Where to find it

- Source code: https://github.com/MilsiOS/milsi-tools
- Crate page: https://crates.io/crates/input-helper
- API docs: https://docs.rs/input-helper

# input-helper

Easy console input for Rust.

## Install

Add this to your Cargo.toml:

```toml
[dependencies]
input-helper = { path = "path/to/input-helper" }
```

## Quick start

```rust
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("Hello, {}!", name);
}
```

## Documentation

- `docs/01-getting-started.md`
- `docs/02-basic-input.md`
- `docs/03-numbers.md`
- `docs/04-choices.md`
- `docs/05-required-and-passwords.md`
- `docs/06-practice-projects.md`

## Practice projects

See the `practice` folder for small runnable examples.

## Authors

Milsidie & Sinvides
<p align="center">
  <img src="images/banner.png">
</p>

<p align="center">
  <a href="https://github.com/MilsiOS">
    <img src="https://m3-markdown-badges.vercel.app/stars/1/1/MilsiOS/milsi-tools">
  </a>
</p>

<p align="center">
  <img src="https://user-images.githubusercontent.com/73097560/115834477-dbab4500-a447-11eb-908a-139a6edaec5c.gif">
</p>

<p align="center">
  <img src="https://ziadoua.github.io/m3-Markdown-Badges/badges/Rust/rust3.svg" alt="Rust">
  <img src="https://ziadoua.github.io/m3-Markdown-Badges/badges/PowerShell/powershell3.svg" alt="PowerShell">
  <img src="https://ziadoua.github.io/m3-Markdown-Badges/badges/Linux/linux3.svg" alt="Linux">
</p>

# milsi-tools

A small collection of tools and libraries for Rust. Each one solves one simple problem and is easy to use.

## Libraries

### input-helper

A simple library for asking questions in the console.

- Ask for text, numbers, choices, and passwords.
- Keeps asking until the answer is right.
- Does not crash when input ends.
- Works on Windows, Linux, and macOS.

Install:

```toml
[dependencies]
input-helper = "0.2.0"
```

Or with Cargo:

```
cargo add input-helper
```

Use:

```rust
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("Hello, {}!", name);
}
```

Links:

- Crate: https://crates.io/crates/input-helper
- Docs: https://docs.rs/input-helper

## Examples

The `input-helper/examples` folder has small programs that show every function in action.

## Practice

The `input-helper/practice` folder has small complete projects: greeting, quiz, menu, login.

## Documentation

The `input-helper/docs` folder explains everything in plain English, step by step.

## Roadmap

- [ ] Add color support
- [ ] Add menu navigation with arrow keys
- [ ] Add progress bars
- [ ] Add logging library
- [ ] Add config file helper
- [ ] Add more practice projects
- [x] Publish to crates.io

## License

MIT
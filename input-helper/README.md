# input-helper

Easy console input for Rust.

## Install

Add this to your Cargo.toml:

```toml
[dependencies]
input-helper = "0.2.10"
```

Or run:

```
cargo add input-helper
```

## Quick start

```rust
use input_helper::*;

fn main() {
    let name = input("Your name: ");
    println!("Hello, {}!", name);
}
```

## Print text and prompts

Import `print` explicitly because Rust also provides a macro with that name.
Use `std::print!` for the standard behavior. `println!` works as usual.

```rust
use input_helper::print;

fn main() {
    print!("Hello, world!");
    print!("Hello, ");
    print!("world!\n");
    print!("Score: {}", 42);
    println!("Done");
}
```

```text
Hello, world!
Hello, world!
Score: 42
Done
```

The macro checks the last character after formatting. A trailing ASCII space
keeps the line open and flushes the prompt immediately. A final `\n` is kept
as written. Otherwise the macro adds one newline.

With `color-helper`, `print!("{}", red("Your name: "))` ends the line because
the ANSI reset follows the space. To keep the cursor beside a colored prompt,
put the space outside the color call, as in `print!("{} ", red("Your name:"))`.

Run `cargo run --example ex10_print` from the `input-helper` directory.

## Ranged numbers and confirmation

```rust
use input_helper::*;

let age = input_int_in_range("Age (0-120): ", 0, 120);
let pass = input_password_confirm("New password: ");
```

`input_int_in_range` keeps asking until the number fits the range.
`input_password_confirm` asks twice and checks that both values match.

## End of input

When stdin is closed (for example, input is piped from an empty file), the
loop helpers stop instead of hanging. They return a safe default: `0` for
numbers, an empty string for text and passwords, `false` for yes/no.
Use `input_opt` or `input_line_opt` if you need to tell "no input" apart from
an empty line.

## Security helpers

```rust
use input_helper::*;

let hash = sha256_hex(b"secret");
assert!(sha256_verify(b"secret", &hash));
assert!(secure_eq("token", "token"));
```

`sha1_hex` and `sha256_hex` return lowercase hex. `sha1_verify`, `sha256_verify`
and `secure_eq` compare in constant time. SHA-1 is for compatibility only;
use SHA-256 for new code.

## Documentation

- `docs/README.md`
- `docs/01-basics/01-getting-started.md`
- `docs/01-basics/02-installation.md`
- `docs/01-basics/03-basic-input.md`
- `docs/01-basics/04-safe-reading.md`
- `docs/02-types/01-numbers.md`
- `docs/02-types/02-other-types.md`
- `docs/02-types/03-generic-parsing.md`
- `docs/03-choices/01-yes-no.md`
- `docs/03-choices/02-choice.md`
- `docs/03-choices/03-required.md`
- `docs/04-security/01-passwords.md`
- `docs/05-practice/01-projects.md`
- `docs/05-practice/02-ideas.md`
- `docs/06-reference/01-functions.md`
- `docs/06-reference/02-errors.md`

## Links

- Crate: https://crates.io/crates/input-helper
- Docs: https://docs.rs/input-helper
- Source: https://github.com/MilsiOS/milsi-tools

## Practice projects

See the `practice` folder for small runnable examples.

## Authors

Milsidie & Sinvides

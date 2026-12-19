<p align="center">
  <img src="images/banner.png" alt="milsi-tools banner" width="720">
</p>

<p align="center">
  <a href="https://github.com/MilsiOS/milsi-tools/actions/workflows/01-tests.yml"><img src="https://github.com/MilsiOS/milsi-tools/actions/workflows/01-tests.yml/badge.svg" alt="Tests"></a>
  <a href="https://github.com/MilsiOS/milsi-tools/actions/workflows/02-format-lint.yml"><img src="https://github.com/MilsiOS/milsi-tools/actions/workflows/02-format-lint.yml/badge.svg" alt="Format and Lint"></a>
  <a href="https://github.com/MilsiOS/milsi-tools/actions/workflows/03-docs.yml"><img src="https://github.com/MilsiOS/milsi-tools/actions/workflows/03-docs.yml/badge.svg" alt="Documentation"></a>
  <img src="https://img.shields.io/badge/rust-1.88%2B-orange.svg" alt="Rust 1.88+">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT"></a>
</p>

# milsi-tools

Six small Rust libraries. Each one solves one clear problem, stays easy to read, and works on Windows, Linux and macOS.
Start with one crate, not all of them. Every crate has rustdoc, runnable examples, tests, and practice projects.

## Contents

- [Crates](#crates)
- [Quick start](#quick-start)
- [Examples](#examples)
- [Practice projects](#practice-projects)
- [Documentation](#documentation)
- [Continuous integration](#continuous-integration)
- [Dependency and edition policy](#dependency-and-edition-policy)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)

## Crates

| Crate            | Version | What it does                                                             | Links                                                                                            |
| ---------------- | ------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------ |
| `input-helper`   | 0.2.10   | Console input: text, numbers, choices, passwords, retry loops            | [crates.io](https://crates.io/crates/input-helper) · [docs.rs](https://docs.rs/input-helper)     |
| `color-helper`   | 0.1.12  | ANSI colors, RGB, styles, hex colors, sanitizing text                    | [crates.io](https://crates.io/crates/color-helper) · [docs.rs](https://docs.rs/color-helper)     |
| `milsi-config`   | 0.1.7   | Load TOML, YAML, INI and `.env` with defaults and duplicate-key policies | [crates.io](https://crates.io/crates/milsi-config) · [docs.rs](https://docs.rs/milsi-config)     |
| `axum-helper`    | 0.1.6   | JSON errors and a health router for axum services                        | [crates.io](https://crates.io/crates/axum-helper) · [docs.rs](https://docs.rs/axum-helper)       |
| `reqwest-helper` | 0.1.6   | Typed GET/POST helpers with URL scheme validation                        | [crates.io](https://crates.io/crates/reqwest-helper) · [docs.rs](https://docs.rs/reqwest-helper) |
| `api-helper`     | 0.1.6   | JSON responses, shared state and an API router                           | [crates.io](https://crates.io/crates/api-helper) · [docs.rs](https://docs.rs/api-helper)         |

The `config-helper` folder publishes the crate named `milsi-config`; its library is `milsi_config`.

All six crates export the same security helpers: `sha1_hex`, `sha256_hex`, `sha1_verify`, `sha256_verify` and `secure_eq`.

## Quick start

Add only what you need:

```toml
[dependencies]
input-helper = "0.2.10"
color-helper = "0.1.12"
milsi-config = "0.1.7"
axum-helper = "0.1.6"
reqwest-helper = "0.1.6"
api-helper = "0.1.6"
```

Ask a question and print the answer in color:

```rust
use color_helper::red;
use input_helper::input_required;

fn main() {
    let name = input_required("Your name: ");
    println!("{}", red(&format!("Hello, {}!", name)));
}
```

## Examples

Every crate has an `examples` folder. Run one with:

```powershell
cd input-helper
cargo run --example ex3_choice
```

Color-helper also has `cargo run --example custom_colors` for hex colors.

## Practice projects

Each crate has a `practice` folder with seven levels:

`basic`, `beginner`, `elementary`, `intermediate`, `upper-intermediate`, `advanced`, `proficient`

That is 42 small runnable projects. Input-helper also has four early projects: `greeting`, `quiz`, `menu` and `login`.

## Documentation

- Each crate README is a short entry point.
- Full API reference is on [docs.rs](https://docs.rs) — the links are in the table above.
- `input-helper/docs` contains a step-by-step guide in plain English.

## Roadmap

- [x] Publish to crates.io
- [x] Add color support and hex colors
- [x] Add config file helper
- [x] Add web/API helpers
- [x] Add SHA-1 and SHA-256 helpers
- [x] Add practice projects for every crate
- [ ] Add menu navigation with arrow keys
- [ ] Add progress bars
- [ ] Add a logging library

## Continuous integration

Six workflows run on `main` and on pull requests:

1. `01-tests.yml` — tests and doc tests for every crate.
2. `02-format-lint.yml` — formatting and Clippy with `-D warnings`.
3. `03-docs.yml` — rustdoc with `-D warnings` and docs.rs metadata check.
4. `04-publish.yml` — publishes changed crates to crates.io when their version increases.
5. `05-verify-release.yml` — version sync, edition 2024, and package checks.
6. `06-compatibility.yml` — checks Rust 1.88 (MSRV) and builds sample consumers in edition 2021 and 2024.

Publishing needs the `CARGO_REGISTRY_TOKEN` secret configured in the repository settings.

## Dependency and edition policy

Every crate declares `rust-version = "1.88"` and pins its direct dependencies to exact versions with `=`. An update is an explicit change to `Cargo.toml`, never a surprise from a wildcard range. `Cargo.lock` files are committed, and CI builds with `--locked`.

The crates are written in edition 2024. Edition is not inherited by consumers: a project in edition 2021 or edition 2024 can use all six crates. Both cases are built in CI. Public APIs only change in a new minor or major version, so an update never removes a function you already use.

## Contributing

New programmers are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) for setup, tests and PR rules. Use the issue templates and fill in the PR template.

## Security

See [SECURITY.md](SECURITY.md). Do not report vulnerabilities in public issues.

## License

Licensed under the [MIT License](LICENSE).

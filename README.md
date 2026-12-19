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

```toml
[dependencies]
input-helper = "0.2.2"
```

- Crate: https://crates.io/crates/input-helper
- Docs: https://docs.rs/input-helper

### color-helper

ANSI colors and styles for console output.

- 16 colors, RGB, and background colors.
- Bold, italic, underline, strikethrough and more.
- Short functions: `red("...")`, `green("...")`, `bold("...")`.

```toml
[dependencies]
color-helper = "0.1.4"
```

- Crate: https://crates.io/crates/color-helper
- Docs: https://docs.rs/color-helper

### milsi-config

Load config from TOML, YAML, INI and `.env` with defaults.

- One `Config::load("file")` call.
- Defaults and environment variable overrides.
- Builder API for chaining.

```toml
[dependencies]
milsi-config = "0.1.0"
```

- Crate: https://crates.io/crates/milsi-config
- Docs: https://docs.rs/milsi-config

### axum-helper

Small helpers for axum web services.

- `AppResult<T>` and `AppError` with JSON responses.
- `json_error`, `json_with_status`, `not_found`.
- `health_router` with a `/health` endpoint.

```toml
[dependencies]
axum-helper = "0.1.0"
```

- Crate: https://crates.io/crates/axum-helper
- Docs: https://docs.rs/axum-helper

### reqwest-helper

Small helpers for HTTP client code with reqwest.

- `HttpError` and `HttpResult<T>`.
- `ClientExt` — `get_text` and `get_json` on `reqwest::Client`.
- `fetch_text`, `fetch_json`, `post_json`.

```toml
[dependencies]
reqwest-helper = "0.1.0"
```

- Crate: https://crates.io/crates/reqwest-helper
- Docs: https://docs.rs/reqwest-helper

### api-helper

Fast building blocks for APIs in Rust.

- `ApiError` / `ApiResult<T>` with JSON errors.
- `ok`, `created`, `AppState`, `api_router`.
- `fetch_json` for calling other APIs.

```toml
[dependencies]
api-helper = "0.1.0"
```

- Crate: https://crates.io/crates/api-helper
- Docs: https://docs.rs/api-helper

## Examples

Every crate has an `examples` folder with programs you can run with `cargo run --example <name>`.

## Practice

The `input-helper/practice` folder has small complete projects: greeting, quiz, menu, login.

## Documentation

The `input-helper/docs` folder explains everything in plain English, step by step.

## Roadmap

- [x] Publish to crates.io
- [x] Add color support
- [x] Add config file helper
- [x] Add web/API helpers
- [ ] Add menu navigation with arrow keys
- [ ] Add progress bars
- [ ] Add logging library
- [ ] Add more practice projects

## Contributing

New programmers are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) for setup, tests and PR rules. Use the issue templates and fill in the PR template.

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

Every crate declares `rust-version = "1.88"` and pins its direct dependencies to
exact versions with `=`. An update is an explicit change to `Cargo.toml`, never
a surprise from a wildcard range. Each release is tested against the pinned
versions and against the current stable compiler.

The crates are written in edition 2024. Edition is not inherited by consumers:
a project in edition 2021 or edition 2024 can use all six crates. Both cases are
built in CI. Public APIs only change in a new minor or major version, so an
update never removes a function you already use.

## Security

See [SECURITY.md](SECURITY.md). Do not report vulnerabilities in public issues.

## License

MIT

# Contributing

Welcome. This project is a set of small Rust libraries for console apps and APIs. The code is intentionally simple, so you can read one file and understand it.

## Good first steps

1. Read the crate README you want to change.
2. Pick an issue labeled `good first issue`, or open a small issue yourself.
3. Ask questions in the issue if anything is unclear. Beginners are welcome.

## Local setup

```powershell
git clone https://github.com/MilsiOS/milsi-tools.git
cd milsi-tools
rustc --version
```

Install Rust from https://rustup.rs if you do not have it. Edition 2024 needs a recent compiler.

## Run the tests

```powershell
cd <crate-folder>
cargo test --all-targets
cargo test --doc
```

Run all crates:

```powershell
$crates = @('config-helper','input-helper','color-helper','axum-helper','reqwest-helper','api-helper')
foreach ($c in $crates) { Push-Location $c; cargo test --all-targets; Pop-Location }
```

## Code style

- Keep functions small and names obvious.
- Add a rustdoc comment to every public function. Include a short example.
- Do not add a dependency unless it is really needed.
- Use `let _ = ...` instead of `unwrap()` where failure is expected (closed stdin, poisoned mutex).
- Keep everything in edition 2024.

## Before opening a PR

- All tests pass.
- No new warnings.
- README matches the code.
- Fill in the PR template. Say what you are unsure about if you are new.

## Pull request rules

- One change per PR.
- Describe **why**, not only what.
- Link the issue with `Closes #N`.
- A PR is merged when CI is green: tests, format, lint, docs, release checks.

## Commit messages

Use a short prefix:

```
feat: add a new helper
fix: handle empty input gracefully
docs: explain duplicate key policy
test: cover repeated keys
chore: bump version to 0.1.2
```

## Releasing

Publishing is done by CI on `main`. To release:

1. Bump `version` in the crate `Cargo.toml`.
2. Update the version in the crate README.
3. Merge to `main`.

Workflow `04 - Publish to crates.io` compares the local version with crates.io and publishes only changed crates whose version increased. It needs the `CARGO_REGISTRY_TOKEN` secret in repository settings.

## Reporting bugs

Use the Bug report issue template. Include the crate name, version, Rust version, your OS, and the smallest code example that shows the problem.

<p align="center">
  <h1 align="center">review-bingo</h1>
  <p align="center"><strong>Your PR review, but make it a game.</strong></p>
  <p align="center">
    <a href="https://crates.io/crates/review-bingo"><img src="https://img.shields.io/crates/v/review-bingo.svg" alt="crates.io"></a>
    <a href="https://img.shields.io/badge/License-MIT-yellow.svg"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.88%2B-orange.svg" alt="Rust"></a>
    <img src="https://img.shields.io/badge/dependencies-0-brightgreen.svg" alt="Zero dependencies">
  </p>
</p>

**English** | [한국어](README_ko.md)

> A CLI that generates a bingo card of cliché code review comments.
> Zero files are modified, zero reviews are written, zero feelings are hurt.

![demo](demo.gif)

Paste the card into your PR description, then tick a square every time a reviewer says one of these:

```
╔════════════════════════╦════════════════════════╦════════════════════════╦════════════════════════╦════════════════════════╗
║ What if this is null?  ║ Dead code?             ║ Is this thread-safe?   ║ Missing edge case test ║ Formatting: run the    ║
║                        ║                        ║                        ║                        ║ formatter              ║
╠════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╣
║ Hardcoded path         ║ Magic number — a       ║ Avoid global mutable   ║ Use a more descriptive ║ Use const instead of   ║
║                        ║ extract constant       ║ state                  ║ name                   ║ let                    ║
╠════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╣
║ Consider adding error  ║ Could this be a helper ║ FREE SPACE (ship it)   ║ Should we handle       ║ Unnecessary re-render  ║
║ handling here          ║ function?              ║                        ║ timeout?               ║                        ║
╠════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╣
║ Move this to a module  ║ Nit: rename this       ║ Can we avoid cloning   ║ Why not use a map      ║ Consider a type alias  ║
║ separate               ║ variable               ║ here?                  ║ here?                  ║                        ║
╠════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╬════════════════════════╣
║ Should this be async?  ║ Inline this instead    ║ Prefer early return    ║ Add a comment why      ║ Add docs to this fn    ║
║                        ║                        ║                        ║ explaining             ║ public                 ║
╚════════════════════════╩════════════════════════╩════════════════════════╩════════════════════════╩════════════════════════╝

seed: 42  •  --seed 42 to replay this card
```

## Quick Start

```bash
cargo install review-bingo    # or: cargo install --path .

review-bingo                  # fresh card
review-bingo --seed 42        # reproducible card
review-bingo --style ai       # AI code-review flavor
review-bingo --markdown       # paste straight into a PR / issue
```

## Play along with a real review

Feed the review text (or a GitHub issue comment) via stdin and the card marks itself:

```bash
gh pr view 123 --comments | review-bingo --check
# or
cat review.txt | review-bingo --seed 42 --check
```

Hits light up in green, and a completed row, column, or diagonal prints `🎉 BINGO!`.

## Share your card

```bash
review-bingo --seed 42 --markdown
```

| :---: | :---: | :---: | :---: | :---: |
| **What if this is null?** | **Dead code?** | **Is this thread-safe?** | **Missing edge case test** | **Formatting: run the formatter** |
| ✅ **Hardcoded path** | **Magic number — extract a constant** | **Avoid global mutable state** | **Use a more descriptive name** | **Use const instead of let** |
| **Consider adding error handling here** | **Could this be a helper function?** | **FREE SPACE (ship it)** | **Should we handle timeout?** | **Unnecessary re-render** |
| **Move this to a separate module** | **Nit: rename this variable** | **Can we avoid cloning here?** | **Why not use a map here?** | **Consider a type alias** |
| **Should this be async?** | **Inline this instead** | **Prefer early return** | **Add a comment explaining why** | **Add docs to this public fn** |

## Options

| Flag | Description |
| --- | --- |
| `--style <classic\|ai>` | Phrase deck (default: `classic`) |
| `--seed <N>` | Deterministic card |
| `--markdown` | GitHub-flavored markdown table |
| `--check` | Read review text from stdin and mark hits |
| `--list` | Print all phrases in the deck |
| `-h, --help` | Show help |

## Contributing

New cliché phrases are the best contribution. Add one to `CLASSIC` or `AI` in `src/main.rs` and open a PR — make sure you've actually received it in a review first.

```bash
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

## License

MIT — see [LICENSE](LICENSE).

# rust-solitaire

[![crates.io](https://img.shields.io/crates/v/rumenx-solitaire.svg)](https://crates.io/crates/rumenx-solitaire)

Klondike solitaire rules as a Rust library. Version 0.1.0 deals one 52-card game from a seed, draws one card at a time, and accepts or rejects each move. The same seed deals the same layout.

Draw-3, Spider, and FreeCell are not in this version.

## Use

```rust
use rumenx_solitaire::{Game, Place, Zone};

fn main() {
    let mut game = Game::deal(7);
    game.draw().expect("a new game has a stock");

    let from = Place {
        zone: Zone::Waste,
        index: 0,
    };
    let to = Place {
        zone: Zone::Foundation,
        index: 0,
    };
    let _played = game.move_cards(from, to, 1);

    let _snapshot = game.state();
    let _won = game.is_won();
}
```

| Method | Effect |
| --- | --- |
| `Game::deal(seed)` | Seven columns, 24 stock cards, an empty waste, and four empty foundations. |
| `state` | Every card, its face-up flag, and the pile it is in. |
| `move_cards(from, to, count)` | Move one face-up card, or a face-up descending alternating-color pile. |
| `draw` | Turn one stock card onto the waste. |
| `recycle` | When the stock is empty, turn the waste back into the stock. |
| `undo` / `redo` | Restore the previous layout, including a card that was turned face-up. |
| `is_won` | True when each foundation holds 13 cards. |

Tableau columns build down in alternating colors. An empty column accepts a king. Foundations build up by suit from ace to king. An illegal move returns `SolitaireError` and leaves the layout unchanged.

`state()` serializes with `serde`. Face-up flags use the JSON name `faceUp`.

## Tests

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo audit
```

## Related projects

- [rust-solitaire](https://github.com/RumenDamyanov/rust-solitaire) — this library
- [solitaire-app](https://github.com/RumenDamyanov/solitaire-app) — desktop window that calls this crate

## Publish

Publishing a GitHub release runs [publish.yml](.github/workflows/publish.yml) when that file is already in the tagged commit. The release tag must be `v` plus the version in `Cargo.toml`, such as `v0.1.0`. The workflow checks formatting, Clippy, and tests, then publishes `rumenx-solitaire` with `CARGO_REGISTRY_TOKEN`. Actions can also start the same workflow with **Run workflow** on `master`.

## Project documents

- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Changelog](CHANGELOG.md)
- [License](LICENSE.md)

//! Klondike solitaire rules as a library.
//!
//! [`Game::deal`](crate::Game::deal) starts a draw-1 game from a seed. The same seed
//! deals the same cards.

pub mod engine;
pub mod rules;

pub use engine::deck::Deck;
pub use engine::game::{Game, SolitaireError};
pub use engine::types::{Card, CardSlot, Color, GameState, Place, Rank, Suit, Zone};

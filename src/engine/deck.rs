use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use super::types::{Card, Rank, Suit};

/// A 52-card deck.
pub struct Deck;

impl Deck {
    /// One card of each rank and suit, ordered by suit then rank.
    #[must_use]
    pub fn standard() -> Vec<Card> {
        let mut cards = Vec::with_capacity(52);
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                cards.push(Card { rank, suit });
            }
        }
        cards
    }

    /// Shuffle a standard deck. The same seed returns the same order.
    #[must_use]
    pub fn shuffled(seed: u64) -> Vec<Card> {
        let mut cards = Self::standard();
        let mut rng = StdRng::seed_from_u64(seed);
        cards.shuffle(&mut rng);
        cards
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::Deck;

    #[test]
    fn deck_is_52_unique_cards() {
        let cards = Deck::shuffled(1);
        assert_eq!(cards.len(), 52);
        let unique: HashSet<_> = cards.iter().copied().collect();
        assert_eq!(unique.len(), 52);
    }

    #[test]
    fn deck_same_seed_matches() {
        assert_eq!(Deck::shuffled(42), Deck::shuffled(42));
    }

    #[test]
    fn deck_fixed_seeds_differ() {
        assert_ne!(Deck::shuffled(1), Deck::shuffled(2));
    }
}

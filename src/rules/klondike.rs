use crate::engine::types::{Card, CardSlot, GameState, Rank};

/// Deal order for a shuffled 52-card deck.
///
/// Cards are taken from the front. Column `i` (0-based) receives `i + 1` cards,
/// and only its last card is face-up. The first undealt card is the top of the
/// stock, so it is the first card [`crate::Game::draw`] turns over. Recycling
/// the waste reverses it: the first card drawn becomes the next card drawn.
pub fn layout(cards: &[Card]) -> GameState {
    assert_eq!(cards.len(), 52, "klondike uses one 52-card deck");

    let mut cursor = 0;
    let mut tableau: [Vec<CardSlot>; 7] = std::array::from_fn(|_| Vec::new());
    for (column, pile) in tableau.iter_mut().enumerate() {
        for row in 0..=column {
            pile.push(CardSlot {
                card: cards[cursor],
                face_up: row == column,
            });
            cursor += 1;
        }
    }

    let mut stock: Vec<CardSlot> = cards[cursor..]
        .iter()
        .copied()
        .map(|card| CardSlot {
            card,
            face_up: false,
        })
        .collect();
    stock.reverse();

    GameState {
        tableau,
        foundations: std::array::from_fn(|_| Vec::new()),
        stock,
        waste: Vec::new(),
    }
}

/// Cards are ordered from the bottom of the pile to the top.
#[must_use]
pub fn is_descending_run(cards: &[Card]) -> bool {
    cards.windows(2).all(|pair| {
        let higher = pair[0];
        let lower = pair[1];
        lower.rank.value() + 1 == higher.rank.value() && lower.color() != higher.color()
    })
}

/// `onto` is the current top of the destination column. `None` means the column is empty.
#[must_use]
pub fn fits_tableau(card: Card, onto: Option<Card>) -> bool {
    match onto {
        None => card.rank == Rank::King,
        Some(top) => card.color() != top.color() && card.rank.value() + 1 == top.rank.value(),
    }
}

/// `onto` is the current top of the destination foundation. `None` means it is empty.
#[must_use]
pub fn fits_foundation(card: Card, onto: Option<Card>) -> bool {
    match onto {
        None => card.rank == Rank::Ace,
        Some(top) => card.suit == top.suit && top.rank.value() + 1 == card.rank.value(),
    }
}

#[cfg(test)]
mod tests {
    use super::layout;
    use crate::engine::deck::Deck;

    #[test]
    fn deal_column_order_follows_the_deck() {
        let cards = Deck::standard();
        let state = layout(&cards);

        assert_eq!(state.tableau[0].len(), 1);
        assert_eq!(state.tableau[0][0].card, cards[0]);
        assert!(state.tableau[0][0].face_up);

        assert_eq!(state.tableau[1].len(), 2);
        assert_eq!(state.tableau[1][0].card, cards[1]);
        assert!(!state.tableau[1][0].face_up);
        assert_eq!(state.tableau[1][1].card, cards[2]);
        assert!(state.tableau[1][1].face_up);

        assert_eq!(state.tableau[6].len(), 7);
        assert!(state.tableau[6][..6].iter().all(|slot| !slot.face_up));
        assert!(state.tableau[6][6].face_up);

        assert_eq!(
            state
                .tableau
                .iter()
                .map(|column| column.len())
                .sum::<usize>(),
            28
        );
        assert_eq!(state.stock.len(), 24);
        assert!(state.stock.iter().all(|slot| !slot.face_up));
        assert_eq!(state.stock.last().unwrap().card, cards[28]);
        assert_eq!(state.tableau[6][6].card, cards[27]);
        assert!(state.waste.is_empty());
        assert!(state.foundations.iter().all(|pile| pile.is_empty()));
    }
}

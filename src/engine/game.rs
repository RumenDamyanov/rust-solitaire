use crate::engine::deck::Deck;
use crate::engine::moves;
use crate::engine::types::{GameState, Place};
use crate::rules::klondike;

/// Why a play was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SolitaireError {
    #[error("nothing to undo")]
    NothingToUndo,
    #[error("nothing to redo")]
    NothingToRedo,
    #[error("the stock is empty")]
    EmptyStock,
    #[error("the waste is empty")]
    EmptyWaste,
    #[error("the stock still has cards")]
    StockNotEmpty,
    #[error("that move is not legal")]
    IllegalMove,
    #[error("that pile does not exist")]
    BadPlace,
}

/// One Klondike game and its undo history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    state: GameState,
    undo: Vec<GameState>,
    redo: Vec<GameState>,
}

impl Game {
    /// Deal a draw-1 Klondike game. The same seed always deals the same cards.
    #[must_use]
    pub fn deal(seed: u64) -> Self {
        Self {
            state: klondike::layout(&Deck::shuffled(seed)),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The piles a window can draw.
    #[must_use]
    pub fn state(&self) -> GameState {
        self.state.clone()
    }

    /// Move a face-up card or a face-up pile.
    ///
    /// `count` is the number of cards taken from the top of `from`. An illegal
    /// move leaves the game unchanged.
    pub fn move_cards(
        &mut self,
        from: Place,
        to: Place,
        count: usize,
    ) -> Result<(), SolitaireError> {
        let next = moves::move_cards(&self.state, from, to, count)?;
        self.commit(next);
        Ok(())
    }

    /// Draw one card from the stock onto the waste.
    pub fn draw(&mut self) -> Result<(), SolitaireError> {
        let next = moves::draw(&self.state)?;
        self.commit(next);
        Ok(())
    }

    /// Flip the waste back into the stock after the stock is empty.
    pub fn recycle(&mut self) -> Result<(), SolitaireError> {
        let next = moves::recycle(&self.state)?;
        self.commit(next);
        Ok(())
    }

    /// Reverse the last successful draw, recycle, or move.
    pub fn undo(&mut self) -> Result<(), SolitaireError> {
        let previous = self.undo.pop().ok_or(SolitaireError::NothingToUndo)?;
        self.redo.push(self.state.clone());
        self.state = previous;
        Ok(())
    }

    /// Reapply the last undone action.
    pub fn redo(&mut self) -> Result<(), SolitaireError> {
        let next = self.redo.pop().ok_or(SolitaireError::NothingToRedo)?;
        self.undo.push(self.state.clone());
        self.state = next;
        Ok(())
    }

    /// True when every foundation holds thirteen cards.
    #[must_use]
    pub fn is_won(&self) -> bool {
        self.state.is_won()
    }

    fn commit(&mut self, next: GameState) {
        self.undo.push(self.state.clone());
        self.state = next;
        self.redo.clear();
    }

    #[cfg(test)]
    pub(crate) fn from_layout(state: GameState) -> Self {
        Self {
            state,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Game;
    use crate::SolitaireError;
    use crate::engine::deck::Deck;
    use crate::engine::types::{Card, CardSlot, GameState, Place, Rank, Suit, Zone};

    fn card(rank: Rank, suit: Suit) -> Card {
        Card { rank, suit }
    }

    fn up(card: Card) -> CardSlot {
        CardSlot {
            card,
            face_up: true,
        }
    }

    fn down(card: Card) -> CardSlot {
        CardSlot {
            card,
            face_up: false,
        }
    }

    fn place(zone: Zone, index: usize) -> Place {
        Place { zone, index }
    }

    fn columns(fill: impl Fn(usize) -> Vec<CardSlot>) -> [Vec<CardSlot>; 7] {
        std::array::from_fn(fill)
    }

    fn game_with(tableau: [Vec<CardSlot>; 7], waste: Vec<CardSlot>) -> Game {
        Game::from_layout(GameState {
            tableau,
            foundations: std::array::from_fn(|_| Vec::new()),
            stock: Vec::new(),
            waste,
        })
    }

    fn card_count(state: &GameState) -> usize {
        state.tableau.iter().map(Vec::len).sum::<usize>()
            + state.foundations.iter().map(Vec::len).sum::<usize>()
            + state.stock.len()
            + state.waste.len()
    }

    #[test]
    fn deal_lays_out_klondike() {
        let state = Game::deal(7).state();
        assert_eq!(state.tableau.iter().map(Vec::len).sum::<usize>(), 28);
        assert_eq!(state.stock.len(), 24);
        assert!(state.waste.is_empty());
        assert!(state.foundations.iter().all(Vec::is_empty));
        for (index, column) in state.tableau.iter().enumerate() {
            assert_eq!(column.len(), index + 1);
            assert!(column[..column.len() - 1].iter().all(|slot| !slot.face_up));
            assert!(column.last().unwrap().face_up);
        }
        assert_eq!(card_count(&state), 52);
        assert!(!Game::deal(7).is_won());
    }

    #[test]
    fn deal_same_seed_matches() {
        assert_eq!(Game::deal(7).state(), Game::deal(7).state());
        assert_ne!(Game::deal(7).state(), Game::deal(8).state());
    }

    #[test]
    fn deal_draws_the_first_stock_card() {
        let cards = Deck::shuffled(5);
        let mut game = Game::deal(5);
        game.draw().unwrap();
        let waste = game.state().waste;
        assert_eq!(waste.len(), 1);
        assert_eq!(waste[0].card, cards[28]);
        assert!(waste[0].face_up);
        assert_eq!(game.state().stock.len(), 23);
    }

    #[test]
    fn deal_state_roundtrips_through_json() {
        let state = Game::deal(3).state();
        let json = serde_json::to_string(&state).unwrap();
        let restored: GameState = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, state);
        assert!(json.contains("faceUp"));
    }

    #[test]
    fn moves_draw_twice() {
        let mut game = Game::deal(9);
        let before = game.state();
        game.draw().unwrap();
        game.draw().unwrap();
        let state = game.state();
        assert_eq!(state.stock.len(), 22);
        assert_eq!(state.waste.len(), 2);
        assert!(state.waste.iter().all(|slot| slot.face_up));
        assert_eq!(
            state.waste[0].card,
            before.stock[before.stock.len() - 1].card
        );
        assert_eq!(
            state.waste[1].card,
            before.stock[before.stock.len() - 2].card
        );
    }

    #[test]
    fn moves_recycle_restores_draw_order() {
        let mut game = Game::deal(4);
        game.draw().unwrap();
        let first = game.state().waste[0].card;
        while game.draw().is_ok() {}
        let exhausted = game.state();
        assert!(exhausted.stock.is_empty());
        assert_eq!(exhausted.waste.len(), 24);
        assert_eq!(game.draw(), Err(SolitaireError::EmptyStock));
        assert_eq!(game.state(), exhausted);

        game.recycle().unwrap();
        let recycled = game.state();
        assert!(recycled.waste.is_empty());
        assert_eq!(recycled.stock.len(), 24);
        assert!(recycled.stock.iter().all(|slot| !slot.face_up));

        game.draw().unwrap();
        assert_eq!(game.state().waste[0].card, first);
    }

    #[test]
    fn moves_recycle_rejects_a_stock_that_still_has_cards() {
        let mut game = Game::deal(4);
        let before = game.state();
        assert_eq!(game.recycle(), Err(SolitaireError::StockNotEmpty));
        assert_eq!(game.state(), before);
        assert_eq!(game.undo(), Err(SolitaireError::NothingToUndo));
    }

    #[test]
    fn moves_legal_alternating_tableau() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![up(card(Rank::Seven, Suit::Hearts))];
        tableau[1] = vec![up(card(Rank::Six, Suit::Spades))];
        let mut game = game_with(tableau, Vec::new());
        game.move_cards(place(Zone::Tableau, 1), place(Zone::Tableau, 0), 1)
            .unwrap();
        let state = game.state();
        assert!(state.tableau[1].is_empty());
        assert_eq!(state.tableau[0].len(), 2);
        assert_eq!(state.tableau[0][1].card, card(Rank::Six, Suit::Spades));
        assert_eq!(card_count(&state), 2);
    }

    #[test]
    fn moves_illegal_same_color_keeps_the_board() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![up(card(Rank::Six, Suit::Hearts))];
        tableau[1] = vec![up(card(Rank::Five, Suit::Diamonds))];
        let mut game = game_with(tableau, Vec::new());
        let before = game.state();
        let error = game
            .move_cards(place(Zone::Tableau, 1), place(Zone::Tableau, 0), 1)
            .unwrap_err();
        assert_eq!(error, SolitaireError::IllegalMove);
        assert_eq!(game.state(), before);
    }

    #[test]
    fn moves_king_to_empty_column() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![up(card(Rank::King, Suit::Spades))];
        tableau[1] = vec![up(card(Rank::Five, Suit::Hearts))];
        let mut game = game_with(tableau, Vec::new());
        game.move_cards(place(Zone::Tableau, 0), place(Zone::Tableau, 2), 1)
            .unwrap();
        let state = game.state();
        assert!(state.tableau[0].is_empty());
        assert_eq!(state.tableau[2][0].card, card(Rank::King, Suit::Spades));

        let rejected = game
            .move_cards(place(Zone::Tableau, 1), place(Zone::Tableau, 0), 1)
            .unwrap_err();
        assert_eq!(rejected, SolitaireError::IllegalMove);
    }

    #[test]
    fn moves_ace_then_two_on_foundation() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![up(card(Rank::King, Suit::Clubs))];
        let waste = vec![
            up(card(Rank::Two, Suit::Hearts)),
            up(card(Rank::Ace, Suit::Hearts)),
        ];
        let mut game = game_with(tableau, waste);
        game.move_cards(place(Zone::Waste, 0), place(Zone::Foundation, 0), 1)
            .unwrap();
        game.move_cards(place(Zone::Waste, 0), place(Zone::Foundation, 0), 1)
            .unwrap();
        let state = game.state();
        assert!(state.waste.is_empty());
        assert_eq!(state.foundations[0].len(), 2);
        assert_eq!(state.foundations[0][0].card, card(Rank::Ace, Suit::Hearts));
        assert_eq!(state.foundations[0][1].card, card(Rank::Two, Suit::Hearts));

        let mut blocked = game_with(
            columns(|_| Vec::new()),
            vec![up(card(Rank::Ace, Suit::Spades))],
        );
        blocked
            .move_cards(place(Zone::Waste, 0), place(Zone::Foundation, 0), 1)
            .unwrap();
        let spade_ace = blocked.state();
        blocked = Game::from_layout(GameState {
            waste: vec![up(card(Rank::Two, Suit::Hearts))],
            ..spade_ace
        });
        assert_eq!(
            blocked.move_cards(place(Zone::Waste, 0), place(Zone::Foundation, 0), 1),
            Err(SolitaireError::IllegalMove)
        );
        assert_eq!(blocked.state().foundations[0].len(), 1);
        assert_eq!(
            blocked.state().foundations[0][0].card,
            card(Rank::Ace, Suit::Spades)
        );
    }

    #[test]
    fn moves_reveal_face_down_card() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![
            down(card(Rank::Five, Suit::Hearts)),
            up(card(Rank::King, Suit::Clubs)),
        ];
        let mut game = game_with(tableau, Vec::new());
        game.move_cards(place(Zone::Tableau, 0), place(Zone::Tableau, 1), 1)
            .unwrap();
        let state = game.state();
        assert_eq!(state.tableau[0].len(), 1);
        assert!(state.tableau[0][0].face_up);
        assert_eq!(state.tableau[0][0].card, card(Rank::Five, Suit::Hearts));
        assert_eq!(state.tableau[1][0].card, card(Rank::King, Suit::Clubs));
    }

    #[test]
    fn moves_face_up_pile() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![
            up(card(Rank::Seven, Suit::Hearts)),
            up(card(Rank::Six, Suit::Spades)),
        ];
        tableau[1] = vec![up(card(Rank::Eight, Suit::Clubs))];
        let mut game = game_with(tableau, Vec::new());
        game.move_cards(place(Zone::Tableau, 0), place(Zone::Tableau, 1), 2)
            .unwrap();
        let state = game.state();
        assert!(state.tableau[0].is_empty());
        assert_eq!(
            state.tableau[1]
                .iter()
                .map(|slot| slot.card)
                .collect::<Vec<_>>(),
            vec![
                card(Rank::Eight, Suit::Clubs),
                card(Rank::Seven, Suit::Hearts),
                card(Rank::Six, Suit::Spades),
            ]
        );

        let mut broken = columns(|_| Vec::new());
        broken[0] = vec![
            up(card(Rank::Seven, Suit::Hearts)),
            up(card(Rank::Six, Suit::Diamonds)),
        ];
        broken[1] = vec![up(card(Rank::Eight, Suit::Clubs))];
        let mut rejected = game_with(broken, Vec::new());
        let before = rejected.state();
        assert_eq!(
            rejected.move_cards(place(Zone::Tableau, 0), place(Zone::Tableau, 1), 2),
            Err(SolitaireError::IllegalMove)
        );
        assert_eq!(rejected.state(), before);
    }

    #[test]
    fn undo_reveal_and_recycle() {
        let mut tableau = columns(|_| Vec::new());
        tableau[0] = vec![
            down(card(Rank::Five, Suit::Hearts)),
            up(card(Rank::King, Suit::Clubs)),
        ];
        let mut game = game_with(tableau, Vec::new());
        let dealt = game.state();
        game.move_cards(place(Zone::Tableau, 0), place(Zone::Tableau, 1), 1)
            .unwrap();
        assert!(game.state().tableau[0][0].face_up);
        game.undo().unwrap();
        assert_eq!(game.state(), dealt);
        assert!(!game.state().tableau[0][0].face_up);
        game.redo().unwrap();
        assert!(game.state().tableau[0][0].face_up);

        let mut drawing = Game::deal(11);
        let opening = drawing.state();
        while drawing.draw().is_ok() {}
        drawing.recycle().unwrap();
        let recycled = drawing.state();
        drawing.undo().unwrap();
        assert!(drawing.state().stock.is_empty());
        assert_eq!(drawing.state().waste.len(), 24);
        drawing.redo().unwrap();
        assert_eq!(drawing.state(), recycled);
        while drawing.undo().is_ok() {}
        assert_eq!(drawing.state(), opening);
    }

    #[test]
    fn undo_clears_redo_after_a_new_action() {
        let mut game = Game::deal(12);
        game.draw().unwrap();
        game.undo().unwrap();
        game.draw().unwrap();
        assert_eq!(game.redo(), Err(SolitaireError::NothingToRedo));
    }

    #[test]
    fn win_requires_every_foundation_full() {
        assert!(!Game::deal(1).is_won());

        let mut foundations: [Vec<CardSlot>; 4] = std::array::from_fn(|_| Vec::new());
        for (index, suit) in Suit::ALL.into_iter().enumerate() {
            foundations[index] = Rank::ALL
                .into_iter()
                .map(|rank| up(card(rank, suit)))
                .collect();
        }
        let won = Game::from_layout(GameState {
            tableau: columns(|_| Vec::new()),
            foundations,
            stock: Vec::new(),
            waste: Vec::new(),
        });
        assert!(won.is_won());

        let mut almost = won.clone();
        almost
            .move_cards(place(Zone::Foundation, 0), place(Zone::Tableau, 0), 1)
            .unwrap();
        assert!(!almost.is_won());
        assert_eq!(almost.state().foundations[0].len(), 12);
        assert_eq!(almost.state().tableau[0][0].card.rank, Rank::King);
        almost.undo().unwrap();
        assert!(almost.is_won());
    }
}

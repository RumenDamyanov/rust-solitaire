use crate::engine::game::SolitaireError;
use crate::engine::types::{GameState, Place, Zone};
use crate::rules::klondike::{fits_foundation, fits_tableau, is_descending_run};

/// Move `count` cards from the top of `from` onto `to`.
pub(crate) fn move_cards(
    state: &GameState,
    from: Place,
    to: Place,
    count: usize,
) -> Result<GameState, SolitaireError> {
    if count == 0 || from == to {
        return Err(SolitaireError::IllegalMove);
    }
    if matches!(from.zone, Zone::Stock) {
        return Err(SolitaireError::IllegalMove);
    }
    if matches!(from.zone, Zone::Waste | Zone::Foundation) && count != 1 {
        return Err(SolitaireError::IllegalMove);
    }
    if matches!(to.zone, Zone::Foundation) && count != 1 {
        return Err(SolitaireError::IllegalMove);
    }

    let source = state.pile(from)?;
    if source.len() < count {
        return Err(SolitaireError::IllegalMove);
    }
    let start = source.len() - count;
    if source[start..].iter().any(|slot| !slot.face_up) {
        return Err(SolitaireError::IllegalMove);
    }
    let cards: Vec<_> = source[start..].iter().map(|slot| slot.card).collect();
    if !is_descending_run(&cards) {
        return Err(SolitaireError::IllegalMove);
    }

    let destination = state.pile(to)?;
    let onto = destination.last().map(|slot| slot.card);
    let Some(bottom) = cards.first().copied() else {
        return Err(SolitaireError::IllegalMove);
    };
    let legal = match to.zone {
        Zone::Tableau => fits_tableau(bottom, onto),
        Zone::Foundation => fits_foundation(bottom, onto),
        Zone::Stock | Zone::Waste => return Err(SolitaireError::IllegalMove),
    };
    if !legal {
        return Err(SolitaireError::IllegalMove);
    }

    let mut next = state.clone();
    let taken = next.pile_mut(from)?.split_off(start);
    if from.zone == Zone::Tableau {
        if let Some(top) = next.pile_mut(from)?.last_mut() {
            top.face_up = true;
        }
    }
    next.pile_mut(to)?.extend(taken);
    Ok(next)
}

/// Turn the top stock card onto the waste.
pub(crate) fn draw(state: &GameState) -> Result<GameState, SolitaireError> {
    let mut next = state.clone();
    let Some(mut card) = next.stock.pop() else {
        return Err(SolitaireError::EmptyStock);
    };
    card.face_up = true;
    next.waste.push(card);
    Ok(next)
}

/// Turn the waste face-down into a new stock. The first card drawn becomes the next draw.
pub(crate) fn recycle(state: &GameState) -> Result<GameState, SolitaireError> {
    if !state.stock.is_empty() {
        return Err(SolitaireError::StockNotEmpty);
    }
    if state.waste.is_empty() {
        return Err(SolitaireError::EmptyWaste);
    }
    let mut next = state.clone();
    let waste = std::mem::take(&mut next.waste);
    next.stock = waste
        .into_iter()
        .rev()
        .map(|mut slot| {
            slot.face_up = false;
            slot
        })
        .collect();
    Ok(next)
}

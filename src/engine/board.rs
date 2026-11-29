use super::game::SolitaireError;
use super::types::{CardSlot, GameState, Place, Zone};

impl GameState {
    pub(crate) fn pile(&self, place: Place) -> Result<&[CardSlot], SolitaireError> {
        match place.zone {
            Zone::Tableau => self
                .tableau
                .get(place.index)
                .map(Vec::as_slice)
                .ok_or(SolitaireError::BadPlace),
            Zone::Foundation => self
                .foundations
                .get(place.index)
                .map(Vec::as_slice)
                .ok_or(SolitaireError::BadPlace),
            Zone::Stock if place.index == 0 => Ok(&self.stock),
            Zone::Waste if place.index == 0 => Ok(&self.waste),
            Zone::Stock | Zone::Waste => Err(SolitaireError::BadPlace),
        }
    }

    pub(crate) fn pile_mut(&mut self, place: Place) -> Result<&mut Vec<CardSlot>, SolitaireError> {
        match place.zone {
            Zone::Tableau => self
                .tableau
                .get_mut(place.index)
                .ok_or(SolitaireError::BadPlace),
            Zone::Foundation => self
                .foundations
                .get_mut(place.index)
                .ok_or(SolitaireError::BadPlace),
            Zone::Stock if place.index == 0 => Ok(&mut self.stock),
            Zone::Waste if place.index == 0 => Ok(&mut self.waste),
            Zone::Stock | Zone::Waste => Err(SolitaireError::BadPlace),
        }
    }

    /// True when all 52 cards sit on the four foundations.
    #[must_use]
    pub(crate) fn is_won(&self) -> bool {
        self.foundations.iter().all(|pile| pile.len() == 13)
            && self.tableau.iter().all(|column| column.is_empty())
            && self.stock.is_empty()
            && self.waste.is_empty()
    }
}

// #[error_code] tells Anchor that this enum contains custom smart-contract errors.
// InsufficientFunds is meant for cases where the maker cannot deposit enough tokens.
// InvalidMint is meant for cases where the wrong token mint is supplied.
// InvalidMaker is meant for cases where someone other than the maker tries to cancel.

use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Maker does not have enough tokens to lock in escrow.")]
    InsufficientFunds,

    #[msg("Taker provided the wrong mint for this escrow.")]
    InvalidMint,

    #[msg("Only the maker can cancel this escrow.")]
    InvalidMaker,
}




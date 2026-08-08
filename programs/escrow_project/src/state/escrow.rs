
// escrow.rs
//
// This file defines the Escrow account. Escrow account stores data, not tokens.
// The vault stores the actual SPL tokens.
//
// The Escrow account is a Program Derived Address (PDA) that stores
// the information about one escrow offer.
//
// It does NOT store the tokens themselves.
//
// Instead:
//
// - The Escrow account stores the trade information.
// - The vault token account stores the offered tokens.
//
// Think of it like this:
//
//     Escrow PDA
//     -------------------------
//     Maker
//     Offered token
//     Requested token
//     Offered amount
//     Requested amount
//     Vault address
//     Bump
//     Escrow ID
//
//              │
//              │ points to
//              ▼
//
//     Vault Token Account
//     -------------------------
//     Offered SPL tokens
//
// Example:
//
// Alice wants to trade:
//
//     100 Token A
//
// for
//
//      50 Token B
//
// The Escrow account remembers the details of that offer,
// while the vault safely holds Alice's 100 Token A until:
//
// - Bob accepts the trade, or
// - Alice cancels the trade.

use anchor_lang::prelude::*;

/// Escrow PDA
///
/// Stores the on-chain state for one escrow offer.
///
/// Only the data that must remain on-chain after the transaction
/// is stored here.
///
/// Temporary accounts passed into instructions are NOT stored here.
#[account]
#[derive(InitSpace)]
pub struct Escrow {

    /// Wallet address of the maker.
    ///
    /// The maker is the user who created the escrow offer.
    ///
    /// This field is later used to:
    ///
    /// - verify who is allowed to cancel the escrow;
    /// - recreate the PDA signer seeds;
    /// - determine who receives rent refunds.
    pub maker: Pubkey,

    /// Mint of the token the maker is offering.
    ///
    /// Example:
    ///
    /// Token A
    pub offered_mint: Pubkey,

    /// Mint of the token the maker wants to receive.
    ///
    /// Example:
    ///
    /// Token B
    pub requested_mint: Pubkey,

    /// Number of offered tokens deposited into the vault.
    ///
    /// Example:
    ///
    /// 100 Token A
    pub offered_amount: u64,

    /// Number of requested tokens expected from the taker.
    ///
    /// Example:
    ///
    /// 50 Token B
    pub requested_amount: u64,

    /// Address of the PDA-controlled vault token account.
    ///
    /// The vault temporarily holds the offered tokens
    /// until the escrow is completed or canceled.
    pub vault: Pubkey,

    /// PDA bump value.
    ///
    /// Anchor finds this value when creating the PDA.
    ///
    /// It is stored so the program can later recreate
    /// the PDA signer during the `take` and `cancel`
    /// instructions.
    pub bump: u8,

    /// Unique identifier for this escrow offer.
    ///
    /// Including the escrow ID in the PDA seeds allows
    /// one wallet to create multiple escrow offers.
    pub escrow_id: u64,
}



// Escrow PDA stores information about the trade and knows where the vault is.
// Vault Token Account actually holds the offered tokens.
// The escrow program controls the vault, not a human.
// The vault is a temporary holding place for the offered tokens until the trade is
// completed or canceled.
// Think of it this way:

// Escrow PDA = Database record, controls access
// Vault = Safe deposit box, stores offered tokens

// Who owns the vault? The PDA owns the vault instead of a human. Benefits: cannot leak
// private key, program controls funds, deterministic address.

// The vault is not just another account—it is:

// an SPL Token Account,
// controlled by a PDA,
// used to temporarily hold the maker's offered tokens.

// Token Flow
// There are three token transfers throughout the entire application.
// make() — maker Alice deposits offered tokens into the vault
// take() — taker Bob deposits requested tokens into the maker's account
// and receives offered tokens from the vault
// cancel() — maker Alice withdraws offered tokens from the vault

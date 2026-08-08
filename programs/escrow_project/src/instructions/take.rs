
// take.rs
//
// This file defines the `take` instruction for the escrow program.
//
// The `take` instruction lets another user accept an existing escrow offer.
//
// For example:
//
// - Alice is the maker.
// - Alice deposited Token A into the vault.
// - Alice wants Token B in return.
// - Bob is the taker.
// - Bob pays Token B to Alice.
// - The vault releases Token A to Bob.
//
// Token flow:
//
//     Bob's Token B Account
//              │
//              │ requested tokens
//              ▼
//     Alice's Token B Account
//
//     PDA-Controlled Vault
//              │
//              │ offered tokens
//              ▼
//      Bob's Token A Account
//
// After both token transfers succeed:
//
// 1. The vault token account is closed.
// 2. The escrow account is closed automatically.
// 3. The remaining SOL used for account rent is returned to the maker.
//
// This instruction therefore performs two token transfers:
//
// Transfer 1:
//     Taker → Maker
//
// Transfer 2:
//     Vault → Taker
//
// These transfers use two different authorities:
//
// - The taker signs Transfer 1 with their wallet.
// - The Escrow PDA signs Transfer 2 using its seeds and bump.
//
// Every Anchor instruction normally has two main parts:
//
// 1. An Accounts struct marked with `#[derive(Accounts)]`.
//    This defines and validates every account the instruction needs.
//
// 2. A handler function.
//    This contains the instruction's actual business logic.

use anchor_lang::prelude::*;

use anchor_spl::token::{
    close_account,
    transfer_checked,
    CloseAccount,
    Mint,
    Token,
    TokenAccount,
    TransferChecked,
};

use crate::state::Escrow;

/// Accounts required to accept an escrow offer.
///
/// Anchor validates these accounts before `take_handler` runs.
/// If any account does not satisfy its constraints, the transaction fails.
#[derive(Accounts)]
pub struct Take<'info> {
    /// The user accepting the escrow offer.
    ///
    /// The taker must sign because tokens will be transferred out of
    /// the taker's requested-token account.
    ///
    /// This account is mutable because it may pay transaction fees.
    #[account(mut)]
    pub taker: Signer<'info>,

    /// The Escrow PDA containing the terms of the trade.
    ///
    /// Anchor checks that:
    ///
    /// - `offered_mint` matches the mint stored in the escrow;
    /// - `requested_mint` matches the mint stored in the escrow;
    /// - `vault` matches the vault stored in the escrow.
    ///
    /// `close = maker` tells Anchor to close the escrow account after
    /// the instruction succeeds and send its remaining SOL rent to the maker.
    #[account(
        mut,
        has_one = offered_mint,
        has_one = requested_mint,
        has_one = vault,
        close = maker,
    )]
    pub escrow: Account<'info, Escrow>,

    /// The wallet that originally created the escrow offer.
    ///
    /// The maker receives:
    ///
    /// - the requested tokens from the taker;
    /// - the SOL rent returned when the vault is closed;
    /// - the SOL rent returned when the escrow account is closed.
    ///
    /// `address = escrow.maker` verifies that this is the same maker
    /// whose public key is stored in the Escrow account.
    #[account(
        mut,
        address = escrow.maker,
    )]
    pub maker: SystemAccount<'info>,

    /// Mint of the token stored in the vault.
    ///
    /// This is the token the maker is offering to the taker.
    pub offered_mint: Account<'info, Mint>,

    /// Mint of the token the maker wants to receive.
    ///
    /// The taker must pay this type of token to accept the offer.
    pub requested_mint: Account<'info, Mint>,

    /// PDA-controlled token account holding the offered tokens.
    ///
    /// The Escrow PDA is the authority for this vault.
    ///
    /// It is mutable because:
    ///
    /// - its token balance will decrease;
    /// - the account will be closed after the transfer.
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,

    /// The taker's token account containing the requested token.
    ///
    /// This is the source account for Transfer 1:
    ///
    ///     Taker → Maker
    ///
    /// Anchor verifies that:
    ///
    /// - it contains the requested token;
    /// - it belongs to the taker.
    #[account(
        mut,
        associated_token::mint = requested_mint,
        associated_token::authority = taker,
    )]
    pub taker_requested_token_account: Account<'info, TokenAccount>,

    /// The maker's token account for the requested token.
    ///
    /// This is the destination account for Transfer 1.
    ///
    /// Anchor verifies that:
    ///
    /// - it contains the requested token;
    /// - it belongs to the maker.
    #[account(
        mut,
        associated_token::mint = requested_mint,
        associated_token::authority = maker,
    )]
    pub maker_requested_token_account: Account<'info, TokenAccount>,

    /// The taker's token account for the offered token.
    ///
    /// This is the destination account for Transfer 2:
    ///
    ///     Vault → Taker
    ///
    /// Anchor verifies that:
    ///
    /// - it contains the offered token;
    /// - it belongs to the taker.
    #[account(
        mut,
        associated_token::mint = offered_mint,
        associated_token::authority = taker,
    )]
    pub taker_offered_token_account: Account<'info, TokenAccount>,

    /// The SPL Token Program.
    ///
    /// The escrow program calls this external program to:
    ///
    /// - transfer requested tokens from the taker to the maker;
    /// - transfer offered tokens from the vault to the taker;
    /// - close the vault token account.
    pub token_program: Program<'info, Token>,
}

/// Accepts an escrow offer and completes the token exchange.
///
/// Steps:
///
/// 1. Recreate the Escrow PDA signer seeds.
/// 2. Transfer the requested tokens from the taker to the maker.
/// 3. Transfer the offered tokens from the vault to the taker.
/// 4. Close the vault token account.
/// 5. Let Anchor close the Escrow PDA automatically.
pub fn take_handler(ctx: Context<Take>) -> Result<()> {
    // Read the escrow account.
    //
    // The escrow stores the token amounts, PDA bump, maker address,
    // mint addresses, vault address, and escrow ID.
    let escrow = &ctx.accounts.escrow;

    // Convert the escrow ID into little-endian bytes.
    //
    // The same byte representation was used when the Escrow PDA
    // was originally created.
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();

    // Recreate the Escrow PDA's signer seeds.
    //
    // A PDA has no private key, so it cannot create a normal wallet
    // signature. Instead, the Solana runtime verifies the original
    // seeds and bump and allows the program to sign on behalf of the PDA.
    //
    // These seeds must exactly match the seeds used in `make.rs`.
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"escrow",
        escrow.maker.as_ref(),
        escrow_id_bytes.as_ref(),
        &[escrow.bump],
    ]];

    // -----------------------------------------------------------------
    // Transfer 1: Taker pays the maker
    // -----------------------------------------------------------------

    // Define the accounts required to transfer the requested tokens
    // from the taker's token account to the maker's token account.
    let transfer_to_maker = TransferChecked {
        // Source: the taker's requested-token account.
        from: ctx
            .accounts
            .taker_requested_token_account
            .to_account_info(),

        // Mint of the token being transferred.
        mint: ctx.accounts.requested_mint.to_account_info(),

        // Destination: the maker's requested-token account.
        to: ctx
            .accounts
            .maker_requested_token_account
            .to_account_info(),

        // The taker owns the source account and authorizes the transfer.
        authority: ctx.accounts.taker.to_account_info(),
    };

    // Create the CPI context for Transfer 1.
    //
    // `CpiContext::new` is used because the taker is a normal wallet
    // signer with a private key. PDA signer seeds are not needed.
    let transfer_to_maker_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_to_maker,
    );

    // Transfer the amount requested by the maker.
    //
    // `transfer_checked` verifies the mint and its decimal precision
    // before completing the transfer.
    transfer_checked(
        transfer_to_maker_ctx,
        escrow.requested_amount,
        ctx.accounts.requested_mint.decimals,
    )?;

    // -----------------------------------------------------------------
    // Transfer 2: Vault releases the offered tokens to the taker
    // -----------------------------------------------------------------

    // Define the accounts required to transfer the offered tokens
    // from the vault to the taker's offered-token account.
    let transfer_to_taker = TransferChecked {
        // Source: the PDA-controlled vault.
        from: ctx.accounts.vault.to_account_info(),

        // Mint of the offered token.
        mint: ctx.accounts.offered_mint.to_account_info(),

        // Destination: the taker's offered-token account.
        to: ctx
            .accounts
            .taker_offered_token_account
            .to_account_info(),

        // The Escrow PDA controls the vault.
        authority: ctx.accounts.escrow.to_account_info(),
    };

    // Create the CPI context for Transfer 2.
    //
    // `new_with_signer` is required because the authority is a PDA.
    // The signer seeds allow the Escrow PDA to authorize the transfer.
    let transfer_to_taker_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_to_taker,
        signer_seeds,
    );

    // Transfer the full offered amount from the vault to the taker.
    transfer_checked(
        transfer_to_taker_ctx,
        escrow.offered_amount,
        ctx.accounts.offered_mint.decimals,
    )?;

    // -----------------------------------------------------------------
    // Close the empty vault
    // -----------------------------------------------------------------

    // Define the accounts required to close the vault token account.
    let close_accounts = CloseAccount {
        // The vault is now empty and can be closed.
        account: ctx.accounts.vault.to_account_info(),

        // The SOL used for the vault's rent is returned to the maker.
        destination: ctx.accounts.maker.to_account_info(),

        // The Escrow PDA controls the vault and must authorize its closure.
        authority: ctx.accounts.escrow.to_account_info(),
    };

    // Build a CPI context that lets the Escrow PDA authorize
    // closing the vault.
    let close_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_accounts,
        signer_seeds,
    );

    // Close the vault token account and return its SOL rent to the maker.
    close_account(close_ctx)?;

    // Anchor automatically closes the Escrow PDA after the handler
    // completes successfully because the Accounts struct contains:
    //
    //     close = maker
    //
    // If either token transfer or the vault closure fails, the entire
    // transaction is rolled back. Solana transactions are atomic, so
    // the program cannot complete only half of the exchange.
    Ok(())
}


// One of the most useful ideas to explain in this file is atomicity: both transfers and the account closures 
// occur in one transaction. If any step fails, all previous changes in that transaction are reversed.

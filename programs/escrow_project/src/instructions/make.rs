
// make.rs
//
// This file defines the `make` instruction for the escrow program.
//
// The maker creates a new escrow offer by:
//
// 1. Creating an Escrow PDA account.
// 2. Creating a token vault controlled by the Escrow PDA.
// 3. Saving the terms of the trade in the Escrow account.
// 4. Transferring the maker's offered tokens into the vault.
//
// Token flow:
//
//     Maker's Token Account
//              │
//              │ offered tokens
//              ▼
//       PDA-Controlled Vault
//
// At this stage, no tokens are sent to the taker.
// The offered tokens remain locked in the vault until someone takes
// the offer or the maker cancels it.
//
// Every Anchor instruction normally has two main parts:
//
// 1. An Accounts struct marked with `#[derive(Accounts)]`.
//    This defines and validates every account the instruction needs.
//
// 2. A handler function.
//    This contains the instruction's actual business logic.

use anchor_lang::prelude::*;

use anchor_spl::associated_token::AssociatedToken;

use anchor_spl::token::{
    transfer_checked,
    Mint,
    Token,
    TokenAccount,
    TransferChecked,
};

use crate::state::Escrow;

/// Accounts required to create a new escrow offer.
///
/// Anchor validates these accounts before `make_handler` runs.
/// If an account does not satisfy its constraints, the transaction fails.
///
/// The `escrow_id` is included in the PDA seeds so the same maker can
/// create multiple escrow offers at the same time.
#[derive(Accounts)]
#[instruction(escrow_id: u64)]
pub struct Make<'info> {
    /// The wallet creating the escrow offer.
    ///
    /// The maker must sign the transaction because:
    ///
    /// - the maker pays to create the new accounts;
    /// - tokens are transferred out of the maker's token account.
    #[account(mut)]
    pub maker: Signer<'info>,

    /// The Escrow PDA account.
    ///
    /// This account stores the terms of the trade, including:
    ///
    /// - the maker's public key;
    /// - the offered and requested token mints;
    /// - the offered and requested amounts;
    /// - the vault address;
    /// - the PDA bump;
    /// - the escrow ID.
    ///
    /// `init` tells Anchor to create this account.
    ///
    /// `payer = maker` means the maker pays the SOL needed for
    /// account creation and rent exemption.
    ///
    /// Anchor accounts require an additional 8 bytes for the
    /// account discriminator.
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [
            b"escrow",
            maker.key().as_ref(),
            &escrow_id.to_le_bytes(),
        ],
        bump,
    )]
    pub escrow: Account<'info, Escrow>,

    /// Mint address of the SPL token the maker is offering.
    ///
    /// For example, the maker may offer Token A.
    pub offered_mint: Account<'info, Mint>,

    /// Mint address of the SPL token the maker wants to receive.
    ///
    /// For example, the maker may request Token B.
    pub requested_mint: Account<'info, Mint>,

    /// The vault that temporarily holds the offered tokens.
    ///
    /// This is an Associated Token Account whose authority is the
    /// Escrow PDA rather than a normal wallet.
    ///
    /// Because the Escrow PDA controls the vault, the program can later
    /// authorize a transfer during the `take` or `cancel` instruction.
    #[account(
        init,
        payer = maker,
        associated_token::mint = offered_mint,
        associated_token::authority = escrow,
    )]
    pub vault: Account<'info, TokenAccount>,

    /// The maker's token account for the offered token.
    ///
    /// The offered tokens begin in this account and are transferred
    /// into the vault during this instruction.
    ///
    /// Anchor verifies that:
    ///
    /// - this account holds the offered token;
    /// - this account belongs to the maker.
    ///
    /// It is mutable because its token balance decreases.
    #[account(
        mut,
        associated_token::mint = offered_mint,
        associated_token::authority = maker,
    )]
    pub maker_token_account: Account<'info, TokenAccount>,

    /// The SPL Token Program.
    ///
    /// The escrow program calls this external program to transfer
    /// tokens from the maker's token account into the vault.
    pub token_program: Program<'info, Token>,

    /// The Associated Token Program.
    ///
    /// Anchor uses this program to create the vault as an
    /// Associated Token Account.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// The Solana System Program.
    ///
    /// Anchor uses this program when creating the Escrow PDA account.
    pub system_program: Program<'info, System>,
}

/// Creates an escrow offer and deposits the offered tokens into the vault.
///
/// Parameters:
///
/// - `escrow_id`: identifies this escrow offer for the maker;
/// - `offered_amount`: number of tokens the maker deposits;
/// - `requested_amount`: number of tokens the maker wants in return.
pub fn make_handler(
    ctx: Context<Make>,
    escrow_id: u64,
    offered_amount: u64,
    requested_amount: u64,
) -> Result<()> {
    // Get mutable access to the newly created Escrow PDA account.
    //
    // It must be mutable because we are about to save the terms
    // of the trade inside it.
    let escrow = &mut ctx.accounts.escrow;

    // Save the maker's wallet address.
    //
    // This is later used to verify who is allowed to cancel the escrow.
    escrow.maker = ctx.accounts.maker.key();

    // Save the mint address of the token being offered.
    escrow.offered_mint = ctx.accounts.offered_mint.key();

    // Save the mint address of the token the maker wants to receive.
    escrow.requested_mint = ctx.accounts.requested_mint.key();

    // Save the number of offered tokens deposited into the vault.
    escrow.offered_amount = offered_amount;

    // Save the number of requested tokens the taker must provide.
    escrow.requested_amount = requested_amount;

    // Save the vault address so later instructions can verify
    // that the correct token account is being used.
    escrow.vault = ctx.accounts.vault.key();

    // Save the bump Anchor found when deriving the Escrow PDA.
    //
    // The program will need this bump later when recreating the PDA
    // signer seeds during `take` or `cancel`.
    escrow.bump = ctx.bumps.escrow;

    // Save the maker-provided escrow ID.
    //
    // Including this ID in the PDA seeds allows one maker to create
    // more than one escrow offer.
    escrow.escrow_id = escrow_id;

    // Define the accounts required by the SPL Token Program's
    // `transfer_checked` instruction.
    let cpi_accounts = TransferChecked {
        // Tokens are taken from the maker's token account.
        from: ctx.accounts.maker_token_account.to_account_info(),

        // The mint identifies which SPL token is being transferred.
        mint: ctx.accounts.offered_mint.to_account_info(),

        // Tokens are deposited into the PDA-controlled vault.
        to: ctx.accounts.vault.to_account_info(),

        // The maker authorizes this transfer by signing the transaction.
        authority: ctx.accounts.maker.to_account_info(),
    };

    // Create the Cross Program Invocation context.
    //
    // A CPI allows this escrow program to call the separate
    // SPL Token Program.
    //
    // `CpiContext::new` is sufficient here because the maker is a normal
    // transaction signer. PDA signer seeds are not needed during `make`.
    let cpi_context = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
    );

    // Transfer the offered tokens from the maker into the vault.
    //
    // `transfer_checked` verifies:
    //
    // - the token mint;
    // - the transfer amount;
    // - the mint's number of decimal places;
    // - the maker's authority;
    // - the maker's available token balance.
    transfer_checked(
        cpi_context,
        offered_amount,
        ctx.accounts.offered_mint.decimals,
    )?;

    // Returning `Ok(())` tells Anchor that the instruction completed
    // successfully.
    Ok(())
}


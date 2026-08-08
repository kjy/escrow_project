// cancel.rs
//
// This instruction lets the maker cancel an escrow that has not been accepted.
//
// Workflow:
// 1. The Escrow PDA signs for the vault.
// 2. The offered tokens are transferred from the vault back to the maker.
// 3. The vault token account is closed.
// 4. The escrow account is closed automatically.
//
// Token flow:
//
//     Vault (PDA)
//         │
//         ▼
//     Maker Token Account
//
// Only the maker who created the escrow is allowed to cancel it.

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

/// Accounts required to cancel an escrow.
///
/// Anchor verifies all of these accounts before the instruction runs.
/// If any constraint fails, the transaction is rejected.
#[derive(Accounts)]
pub struct Cancel<'info> {

    /// The wallet that originally created the escrow.
    /// Must sign the transaction.
    #[account(mut)]
    pub maker: Signer<'info>,

    /// The SPL token mint being returned to the maker.
    pub offered_mint: Account<'info, Mint>,

    /// The escrow account that stores the trade information.
    ///
    /// Anchor checks:
    /// - the maker matches
    /// - the offered mint matches
    /// - the vault matches
    ///
    /// When this instruction finishes successfully,
    /// the escrow account is automatically closed and
    /// its rent is refunded to the maker.
    #[account(
        mut,
        has_one = maker,
        has_one = offered_mint,
        has_one = vault,
        close = maker,
    )]
    pub escrow: Account<'info, Escrow>,

    /// PDA-owned token account holding the maker's deposited tokens.
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,

    /// The maker's Associated Token Account (ATA).
    ///
    /// Refunded tokens are deposited here.
    #[account(
        mut,
        associated_token::mint = offered_mint,
        associated_token::authority = maker,
    )]
    pub maker_token_account: Account<'info, TokenAccount>,

    /// SPL Token Program used to transfer and close token accounts.
    pub token_program: Program<'info, Token>,
}

/// Executes the cancel instruction.
///
/// Steps:
/// 1. Recreate the PDA signer seeds.
/// 2. Transfer tokens from the vault back to the maker.
/// 3. Close the vault token account.
/// 4. The escrow account closes automatically because of `close = maker`.
pub fn cancel_handler(ctx: Context<Cancel>) -> Result<()> {

    // Read the escrow account.
    let escrow = &ctx.accounts.escrow;

    // Convert the escrow ID into bytes.
    // These bytes were used when the PDA was originally created.
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();

    // Recreate the PDA signer.
    //
    // The Escrow PDA owns the vault, so it must authorize
    // transferring tokens and closing the vault.
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"escrow",
        escrow.maker.as_ref(),
        escrow_id_bytes.as_ref(),
        &[escrow.bump],
    ]];

    // Accounts needed for the SPL Token transfer.
    let transfer_accounts = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.offered_mint.to_account_info(),
        to: ctx.accounts.maker_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    // Build a CPI (Cross Program Invocation)
    // that allows the Escrow PDA to sign.
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        signer_seeds,
    );

    // Transfer the maker's deposited tokens
    // from the vault back into the maker's token account.
    transfer_checked(
        transfer_ctx,
        escrow.offered_amount,
        ctx.accounts.offered_mint.decimals,
    )?;

    // Accounts needed to close the vault.
    let close_accounts = CloseAccount {
        account: ctx.accounts.vault.to_account_info(),
        destination: ctx.accounts.maker.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    // Build another CPI for closing the vault.
    let close_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_accounts,
        signer_seeds,
    );

    // Close the vault.
    //
    // Any remaining SOL rent is returned to the maker.
    close_account(close_ctx)?;

    // The escrow account closes automatically because of:
    //
    //     close = maker
    //
    // in the Accounts struct.
    Ok(())
}

use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, MintTo, Burn};

declare_id!("5QyXgQ3iLFaBkPGRaKeBZcdiuGjUuhQVNT2So8q4r2wK");

#[program]
pub mod bonding_curve {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, initial_supply: u64, reverse_ratio: u64) -> Result<()> {
        let curve = &mut ctx.accounts.bonding_curve;
        
        curve.authority = ctx.accounts.authority.key();
        curve.token_mint = ctx.accounts.token_mint.key();
        curve.reverse_mint = ctx.accounts.reverse_mint.key();
        curve.total_supply = initial_supply;
        curve.reverse_balance = 0;
        curve.reverse_ratio = reverse_ratio;
        // get bump from ctx.bumps
        curve.bump = *ctx.bumps.get("bonding_curve").ok_or(ErrorCode::MissingBump)?;
        
        msg!("Initialized bonding curve with reserve ratio: {}", reverse_ratio);

        Ok(())
    }

    pub fn buy_tokens(ctx: Context<BuyTokens>, reverse_amount: u64) -> Result<()> {
        let curve = &mut ctx.accounts.bonding_curve;

        // very simple price function for example: price = total_supply / 1000 + 1
        let current_price = curve.total_supply.checked_div(1000).unwrap_or(0).checked_add(1).ok_or(ErrorCode::Overflow)?;
        let token_to_mint = reverse_amount.checked_div(current_price).ok_or(ErrorCode::Overflow)?;
        
        require!(token_to_mint > 0, BondingCurveError::InsufficientTokens);

        // Transfer reserve (reverse) tokens from user to curve reserve account.
        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.user_reverse_account.to_account_info(),
                to: ctx.accounts.curve_reserve_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );
        token::transfer(transfer_ctx, reverse_amount)?;

        // Mint tokens to the user's token account using PDA as mint authority.
        let seeds = &[b"bc", curve.authority.as_ref(), &[curve.bump]];
        let signer_seeds = &[&seeds[..]];
        let mint_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.bonding_curve.to_account_info(), // PDA must be mint authority
            },
            signer_seeds,
        );
        token::mint_to(mint_ctx, token_to_mint)?;

        curve.total_supply = curve.total_supply.checked_add(token_to_mint).ok_or(ErrorCode::Overflow)?;
        curve.reverse_balance = curve.reverse_balance.checked_add(reverse_amount).ok_or(ErrorCode::Overflow)?;

        msg!("Bought {} tokens for {} reserve tokens", token_to_mint, reverse_amount);

        Ok(())
    }

    pub fn sell_tokens(ctx: Context<SellTokens>, token_amount: u64) -> Result<()> {
        let curve = &mut ctx.accounts.bonding_curve;

        require!(token_amount <= curve.total_supply, BondingCurveError::InsufficientSupply);

        let current_price = curve.total_supply.checked_div(1000).unwrap_or(0).checked_add(1).ok_or(ErrorCode::Overflow)?;
        let reverse_to_return = token_amount.checked_mul(current_price).ok_or(ErrorCode::Overflow)?;

        require!(reverse_to_return <= curve.reverse_balance, BondingCurveError::InsufficientReserve);

        // Burn user's tokens (user must sign)
        let burn_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.token_mint.to_account_info(),
                from: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );
        token::burn(burn_ctx, token_amount)?;

        // Transfer reserve tokens from curve PDA to user
        let seeds = &[b"bc", curve.authority.as_ref(), &[curve.bump]];
        let signer_seeds = &[&seeds[..]];
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.curve_reserve_account.to_account_info(),
                to: ctx.accounts.user_reverse_account.to_account_info(),
                authority: ctx.accounts.bonding_curve.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(transfer_ctx, reverse_to_return)?;

        curve.total_supply = curve.total_supply.checked_sub(token_amount).ok_or(ErrorCode::Overflow)?;
        curve.reverse_balance = curve.reverse_balance.checked_sub(reverse_to_return).ok_or(ErrorCode::Overflow)?;

        msg!("Sold {} tokens for {} reserve tokens", token_amount, reverse_to_return);

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + BondingCurve::INIT_SPACE,
        seeds = [b"bc", authority.key().as_ref()],
        bump,
    )]
    pub bonding_curve: Account<'info, BondingCurve>,

    pub token_mint: Account<'info, Mint>,
    pub reverse_mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BuyTokens<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"bc", bonding_curve.authority.key().as_ref()],
        bump = bonding_curve.bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,
    
    #[account(mut)]
    pub token_mint: Account<'info, Mint>,

    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_reverse_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub curve_reserve_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>
}

#[derive(Accounts)]
pub struct SellTokens<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"bc", bonding_curve.authority.key().as_ref()],
        bump = bonding_curve.bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,

    #[account(mut)]
    pub token_mint: Account<'info, Mint>,

    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_reverse_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub curve_reserve_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>
}

#[account]
pub struct BondingCurve {
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub reverse_mint: Pubkey,
    pub total_supply: u64,
    pub reverse_balance: u64,
    pub reverse_ratio: u64,
    pub bump: u8,
}

impl BondingCurve {
    pub const INIT_SPACE: usize = 32 * 3 + 8 * 3 + 1;
}

#[error_code]
pub enum BondingCurveError {
    #[msg("Insufficient tokens to buy")]
    InsufficientTokens,
    #[msg("Insufficient token supply")]
    InsufficientSupply,
    #[msg("Insufficient reserve balance")]
    InsufficientReserve,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Missing bump in ctx.bumps")]
    MissingBump,
    #[msg("Overflow")]
    Overflow,
}

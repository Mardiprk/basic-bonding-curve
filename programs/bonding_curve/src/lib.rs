use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
declare_id!("5QyXgQ3iLFaBkPGRaKeBZcdiuGjUuhQVNT2So8q4r2wK");

#[program]
pub mod bonding_curve {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, initial_supply: u64, reverse_ratio: u64) -> Result<()> {
        let bonding_curve = &mut ctx.accounts.bonding_curve;
        
        Ok(())
    }
    pub fn buy_tokens(ctx: Context<BuyTokens>, reverse_amount: u64) -> Result<()> {
        Ok(())
    }
    pub fn sell_tokens(ctx: Context<SellTokens>, token_amount: u64) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authorit,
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
    
    pub token_programa: Program<'info, Token>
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
    
    pub token_programa: Program<'info, Token>
}

#[account]
#[derive(InitSpace)]
pub struct BondingCurve{
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub reverse_mint: Pubkey,
    pub total_supply: u64,
    pub reverse_balance: u64,
    pub reverse_ration: u64,
    pub bump: u8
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
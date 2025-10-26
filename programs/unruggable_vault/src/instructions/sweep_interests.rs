use crate::{constants::VAULT_SEEDS, errors::UnruggableError, state::UnruggableVault};
use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::{transfer_checked, TransferChecked},
    token_interface::{
        spl_token_metadata_interface::borsh::BorshDeserialize, Mint, TokenAccount, TokenInterface,
    },
};
use mpl_core::accounts::BaseCollectionV1;
use spl_stake_pool::{state::StakePool, ID};

#[derive(Accounts)]
pub struct SweepInterests<'info> {
    #[account(
        mut,
        seeds=[VAULT_SEEDS.as_bytes(), metaplex_collection.key().as_ref()],
        bump = vault.bump,
        has_one = stake_pool @ UnruggableError::InvalidStakePoolState,
        has_one = lst_vault @ UnruggableError::InvalidVault
    )]
    pub vault: Account<'info, UnruggableVault>,

    #[account(
        owner = mpl_core::ID,
        constraint = metaplex_collection.key == mpl_core::types::Key::CollectionV1 @ UnruggableError::InvalidMetaplexCollection
    )]
    pub metaplex_collection: Account<'info, BaseCollectionV1>,

    #[account(
        address = vault.stake_pool @ UnruggableError::InvalidStakePoolState
    )]
    /// CHECK: ownership check in handler. Additional checks are done by spl-stake-pool
    pub stake_pool: AccountInfo<'info>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program
    )]
    pub lst_vault: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: We will check the mint in program
    pub mint: InterfaceAccount<'info, Mint>,

    #[account( address = vault.fees_collection_account )]
    /// CHECK: can be any pubkey (EOA, multisig, or PDA). We validate via the ATA below.
    pub fee_account: UncheckedAccount<'info>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = fee_account,
        associated_token::token_program = token_program
    )]
    pub fee_collection_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> SweepInterests<'info> {
    pub fn sweep_interests(&mut self) -> Result<()> {
        require!(
            self.stake_pool.owner.key() == ID,
            UnruggableError::InvalidStakePoolOwner
        );

        require!(
            self.metaplex_collection.key() == self.vault.core_collection.key(),
            UnruggableError::InvalidMetaplexCollection
        );

        let mut stake_pool_data = &self.stake_pool.try_borrow_data()?[..];
        let stake_pool_state = StakePool::deserialize(&mut stake_pool_data)
            .map_err(|_| UnruggableError::InvalidStakePoolState)?;

        require!(
            stake_pool_state.pool_mint == self.mint.key(),
            UnruggableError::WrongMintOnLstVault
        );

        let x = self.lst_vault.amount;
        let y = self.vault.total_principal_in_lamports;

        // z, the total lamport value of all the LST tokens held by the vault
        let z = stake_pool_state
            .calc_lamports_withdraw_amount(x)
            .ok_or(UnruggableError::InvalidStakePoolState)?;

        let u = calculate_interest_amount(x, y, z);

        if u > 0 {
            let cpi_program = self.token_program.to_account_info();
            let cpi_instruction = TransferChecked {
                from: self.lst_vault.to_account_info(),
                mint: self.mint.to_account_info(),
                to: self.fee_collection_account.to_account_info(),
                authority: self.vault.to_account_info(),
            };

            let collection_key = self.metaplex_collection.key();
            let s_seeds: &[&[u8]] = &[
                VAULT_SEEDS.as_bytes().as_ref(),
                collection_key.as_ref(),
                &[self.vault.bump],
            ];

            let signer_seeds = &[s_seeds];
            let cpi_context =
                CpiContext::new_with_signer(cpi_program, cpi_instruction, signer_seeds);
            transfer_checked(cpi_context, u, self.mint.decimals)?;
        }

        Ok(())
    }
}

pub fn calculate_interest_amount(
    lst_vault_amount: u64,
    total_principal: u64,
    lamports_withdraw_amount: u64,
) -> u64 {
    if lamports_withdraw_amount <= total_principal {
        return 0;
    }

    let interest_lamports = lamports_withdraw_amount
        .checked_sub(total_principal)
        .unwrap_or(0);
    if interest_lamports == 0 {
        return 0;
    }

    let numerator = lst_vault_amount.checked_mul(interest_lamports).unwrap_or(0);
    numerator.checked_div(lamports_withdraw_amount).unwrap_or(0)
}

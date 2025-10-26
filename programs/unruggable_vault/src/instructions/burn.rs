use crate::{constants::VAULT_SEEDS, errors::UnruggableError, state::UnruggableVault};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{transfer_checked, TransferChecked},
    token_interface::{
        spl_token_metadata_interface::borsh::BorshDeserialize, Mint, TokenAccount, TokenInterface,
    },
};
use mpl_core::{
    accounts::{BaseAssetV1, BaseCollectionV1}, fetch_plugin, instructions::BurnV1CpiBuilder, types::{FreezeDelegate, UpdateAuthority}
};
use spl_stake_pool::{state::StakePool, ID};

#[derive(Accounts)]
pub struct BurnAndRedeem<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        address = vault.stake_pool @ UnruggableError::InvalidStakePoolState
    )]
    /// CHECK: passing through, checks are done by spl-stake-pool
    pub stake_pool: AccountInfo<'info>,

    /// CHECK: We will check the mint in program
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds=[VAULT_SEEDS.as_bytes(), nft_collection.key().as_ref()],
        bump = vault.bump,
        has_one = stake_pool @ UnruggableError::InvalidStakePoolState,
        has_one = lst_vault @ UnruggableError::InvalidVault
    )]
    pub vault: Account<'info, UnruggableVault>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = mint,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_lst_token_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program
    )]
    pub lst_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        owner = mpl_core::ID,
        constraint = nft_collection.key == mpl_core::types::Key::CollectionV1 @ UnruggableError::InvalidMetaplexCollection
    )]
    pub nft_collection: Account<'info, BaseCollectionV1>,

    #[account(
        mut,
        owner = mpl_core::ID,
        constraint = nft_asset.key == mpl_core::types::Key::AssetV1 @ UnruggableError::InvalidNFT, 
    )]
    pub nft_asset: Account<'info, BaseAssetV1>,

    /// CHECK: This is the MPL Core program
    #[account(address = mpl_core::ID)]
    pub mpl_core_program: AccountInfo<'info>,
 
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> BurnAndRedeem<'info> {
    fn verify_nft(&self) -> Result<()> {
        fetch_plugin::<BaseAssetV1, FreezeDelegate>(
            &self.nft_asset.to_account_info(),
            mpl_core::types::PluginType::FreezeDelegate,
        )
        .map_or_else(
            |err| {
                if err.to_string().contains("Plugin not found") {
                    // If plugin is not found, we would just return Ok
                    Ok(())
                } else {
                    Err(err.into())
                }
            },
            |(_, freeze_delegate, _)| {
                require!(!freeze_delegate.frozen, UnruggableError::NFTFrozen);
                Ok(())
            },
        )
    }    

    pub fn burn_and_redeem(&mut self) -> Result<()> {
        self.verify_nft()?;
        require!(
            self.vault.redemption_lamports <= self.vault.total_principal_in_lamports,
            UnruggableError::RedemptionExceedsPrincipal
        );

        let current_time = Clock::get()?.unix_timestamp;
        require!(
            current_time >= self.vault.unlock_time,
            UnruggableError::VaultStillLocked
        );

        require!(
            self.stake_pool.owner.key() == ID,
            UnruggableError::InvalidStakePoolOwner
        );

        let mut stake_pool_data = &self.stake_pool.try_borrow_data()?[..];
        let stake_pool_state = StakePool::deserialize(&mut stake_pool_data)
            .map_err(|_| UnruggableError::InvalidStakePoolState)?;

        require!(
            stake_pool_state.pool_mint == self.mint.key(),
            UnruggableError::WrongMintOnLstVault
        );

        require!(
            self.nft_collection.key() == self.vault.core_collection.key(),
            UnruggableError::InvalidMetaplexCollection
        );

        match self.nft_asset.update_authority {
            UpdateAuthority::Collection(pub_key) => {
                require!(
                    self.vault.core_collection.key() == pub_key.key(),
                    UnruggableError::InvalidMetaplexCollection
                )
            }
            _ => {
                return Err(error!(UnruggableError::InvalidNFT));
            }
        }

        BurnV1CpiBuilder::new(&self.mpl_core_program)
            .asset(&self.nft_asset.to_account_info())
            .collection(Some(&self.nft_collection.to_account_info()))
            .payer(&self.user.to_account_info())
            .authority(Some(&self.user.to_account_info()))
            .invoke()?;

        let redemption_lamports = self.vault.redemption_lamports;
        self.vault.total_principal_in_lamports = self
            .vault
            .total_principal_in_lamports
            .checked_sub(self.vault.redemption_lamports)
            .ok_or(UnruggableError::InsufficientPrincipal)?;

        let jito_sol_equivalent = stake_pool_state
            .calc_pool_tokens_for_deposit(redemption_lamports)
            .ok_or(UnruggableError::InvalidStakePoolState)?;

        require!(
            self.lst_vault.amount >= jito_sol_equivalent,
            UnruggableError::InsufficientAmount
        );

        let cpi_program = self.token_program.to_account_info();
        let cpi_instruction = TransferChecked {
            from: self.lst_vault.to_account_info(),
            mint: self.mint.to_account_info(),
            to: self.user_lst_token_ata.to_account_info(),
            authority: self.vault.to_account_info(),
        };

        let collection_key = self.nft_collection.key();
        let signer_seeds: &[&[&[u8]]] = &[&[
            VAULT_SEEDS.as_bytes(),
            collection_key.as_ref(),
            &[self.vault.bump],
        ]];

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_instruction, signer_seeds);
        transfer_checked(cpi_context, jito_sol_equivalent, self.mint.decimals)?;

        Ok(())
    }
}

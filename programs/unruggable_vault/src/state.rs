use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UnruggableVault {
    /// The key that created the vault
    pub authority: Pubkey,
    /// The key that will receive the fees (This is NOT the token account)
    pub fees_collection_account: Pubkey,
    /// The Pubkey of the stake pool that owns the LST
    pub stake_pool: Pubkey,
    /// SPL Token account that holds the jitoSOL
    pub lst_vault: Pubkey,
    /// Pubkey of a the Metaplex Collection that the NFT must be verified from
    pub core_collection: Pubkey,
    /// Stores the total principal that the NFTs have
    pub total_principal_in_lamports: u64,
    /// The value of jitoSOL (in lamports) that will be transferred upon redemption.
    /// In other words, this is usually the mint price, so users get their principal
    /// back
    pub redemption_lamports: u64,
    /// The timestamp when NFTs can start being burned
    pub unlock_time: i64,
    pub bump: u8,
}

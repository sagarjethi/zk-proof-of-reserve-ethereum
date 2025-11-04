use dotenvy::dotenv;
use std::env;
use anyhow::Result;

pub fn read_por_contract_address() -> Result<String> {
    dotenv().ok();
    env::var("ETHEREUM_SEPOLIA_VAULT_EXAMPLE_CONTRACT_ADDRESS")
        .map_err(|_| anyhow::anyhow!("Missing Sepolia Vault Contract Address!"))
}

pub fn read_por_storage_key() -> Result<String> {
    dotenv().ok();
    env::var("ETHEREUM_SEPOLIA_VAULT_BALANCES_STORAGE_KEY")
        .map_err(|_| anyhow::anyhow!("Missing Sepolia Vault Balances Storage Key!"))
}

pub fn read_sepolia_default_account_address() -> Result<String> {
    dotenv().ok();
    env::var("ETHEREUM_DEFAULT_ACCOUNT_ADDRESS")
        .map_err(|_| anyhow::anyhow!("Missing Ethereum Default Account Address!"))
}

pub fn read_sepolia_url() -> Result<String> {
    dotenv().ok();
    env::var("ETHEREUM_URL").map_err(|_| anyhow::anyhow!("Missing Sepolia url!"))
}

pub async fn read_sepolia_height() -> Result<u64> {
    use alloy::providers::{Provider, ProviderBuilder};
    use std::str::FromStr;
    use url::Url;
    
    let url = read_sepolia_url()?;
    let provider = ProviderBuilder::new().on_http(Url::from_str(&url)?);
    let block = provider
        .get_block_by_number(alloy::eips::BlockNumberOrTag::Latest)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Failed to get Block!"))?;
    Ok(block.header.number)
}

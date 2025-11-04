#[cfg(test)]
mod tests {
    use core::str::FromStr;
    use crate::proof_of_reserve::{ProofOfReserveProver, verify_reserve_proof, verify_simple_reserve_proof};
    use crate::test_utils::{
        read_por_storage_key, read_sepolia_url,
        read_por_contract_address, read_sepolia_default_account_address,
        read_sepolia_height,
    };
    use alloy::providers::{Provider, ProviderBuilder};
    use url::Url;

    #[tokio::test]
    async fn test_reserve_balance_proof() {
        let url = match read_sepolia_url() {
            Ok(url) => url,
            Err(_) => {
                println!("Skipping test: Missing Sepolia URL");
                return;
            }
        };

        let sepolia_height = read_sepolia_height().await.unwrap();
        let account_addr = read_sepolia_default_account_address().unwrap();
        let contract_addr = read_por_contract_address().unwrap();
        
        let prover = ProofOfReserveProver::new(url.clone());
        
        // Slot 0 is where the balance mapping is stored in this specific vault contract
        let proof = prover.get_account_balance_proof(
            &contract_addr,
            &account_addr,
            0,
            sepolia_height
        ).await.unwrap();

        let provider = ProviderBuilder::new().on_http(Url::from_str(&url).unwrap());
        let block = provider
            .get_block_by_number(alloy::eips::BlockNumberOrTag::Number(sepolia_height))
            .await
            .unwrap()
            .unwrap();

        assert!(verify_reserve_proof(&proof, block.header.state_root.as_slice()).unwrap());
    }

    #[tokio::test]
    async fn test_reserve_shares_proof() {
        let url = match read_sepolia_url() {
            Ok(url) => url,
            Err(_) => {
                println!("Skipping test: Missing Sepolia URL");
                return;
            }
        };

        let sepolia_height = read_sepolia_height().await.unwrap();
        let storage_slot_key = read_por_storage_key().unwrap();
        let contract_addr = read_por_contract_address().unwrap();

        let prover = ProofOfReserveProver::new(url.clone());
        
        let proof = prover.get_simple_proof(
            &contract_addr,
            &storage_slot_key,
            sepolia_height
        ).await.unwrap();

        let provider = ProviderBuilder::new().on_http(Url::from_str(&url).unwrap());
        let block = provider
            .get_block_by_number(alloy::eips::BlockNumberOrTag::Number(sepolia_height))
            .await
            .unwrap()
            .unwrap();

        assert!(verify_simple_reserve_proof(&proof, block.header.state_root.as_slice()).unwrap());
    }
}

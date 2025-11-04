#[cfg(feature = "no-zkvm")]
#[cfg(test)]
mod tests {
    use std::str::FromStr;
    
    use crate::{
        merkle_lib::rlp_decode_bytes,
        merkle_lib::types::EthereumAccountProof,
        test_utils::{read_sepolia_height, read_sepolia_url},
    };
    use alloy::providers::{Provider, ProviderBuilder};
    use alloy::rpc::types::EIP1186AccountProofResponse;
    use crate::merkle_lib::MerkleVerifiable;
    use hex::FromHex;
    use url::Url;
    use anyhow::Context;

    #[tokio::test]
    async fn test_account_balance_proof() {
        let url = match read_sepolia_url() {
            Ok(url) => url,
            Err(_) => {
                println!("Skipping test: Missing Sepolia URL");
                return;
            }
        };

        let sepolia_height = read_sepolia_height().await.unwrap();
        let address =
            alloy_primitives::Address::from_hex("0x89efEA02Dc92FD8CcCEefabb59a1104759dF352d")
                .unwrap();

        let provider = ProviderBuilder::new().on_http(Url::from_str(&url).unwrap());

        // Manually fetch proof using alloy provider instead of EvmMerkleRpcClient
        let proof_response: EIP1186AccountProofResponse = provider
            .get_proof(address, vec![])
            .block_id(sepolia_height.into())
            .await
            .unwrap();
            
        let account_proof_nodes: Vec<Vec<u8>> = proof_response.account_proof.iter().map(|b| b.to_vec()).collect();
        
        let leaf_node_decoded = rlp_decode_bytes(
            proof_response
                .account_proof
                .last()
                .context("Failed to get leaf from account proof")
                .unwrap(),
        ).unwrap();

        let stored_account = leaf_node_decoded
            .last()
            .context("Failed to extract account root from leaf")
            .unwrap()
            .to_vec();
            
        let account_proof = EthereumAccountProof::new(
            account_proof_nodes,
            address.to_vec(),
            stored_account,
        );

        println!("Account Proof: {:?}", account_proof.address);

        let block = provider
            .get_block_by_number(alloy::eips::BlockNumberOrTag::Number(sepolia_height))
            .await
            .unwrap()
            .unwrap();

        let state_root = block.header.state_root.as_slice();
        assert!(account_proof.verify(state_root).unwrap());
    }
}

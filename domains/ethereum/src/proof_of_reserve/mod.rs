use crate::merkle_lib::types::{
    EthereumAccount, EthereumCombinedProof, EthereumSimpleProof, RlpDecodable, EthereumAccountProof, EthereumStorageProof
};
use crate::merkle_lib::{digest_keccak, rlp_decode_bytes, MerkleVerifiable};
use alloy::hex::{self, FromHex};
use alloy_sol_types::SolValue;
use alloy_primitives::{U256, Address, FixedBytes};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::rpc::types::EIP1186AccountProofResponse;
use alloy::serde::JsonStorageKey;
use anyhow::{Result, Context};
use url::Url;
use core::str::FromStr;

#[cfg(test)]
mod tests;

/// A prover for generating Proof of Reserve proofs.
/// This struct provides high-level methods to fetch proofs for account balances and storage slots
/// which are essential for proving reserves on-chain.
pub struct ProofOfReserveProver {
    rpc_url: String,
}

impl ProofOfReserveProver {
    /// Creates a new ProofOfReserveProver with the given RPC URL.
    pub fn new(rpc_url: String) -> Self {
        Self {
            rpc_url
        }
    }

    async fn get_proof(&self, key: &str, address: &str, height: u64) -> Result<Vec<u8>> {
        let address_object = Address::from_hex(address)?;
        let provider = ProviderBuilder::new().on_http(Url::from_str(&self.rpc_url)?);
        let proof: EIP1186AccountProofResponse = provider
            .get_proof(address_object, vec![FixedBytes::from_hex(key)?])
            .block_id(height.into())
            .await?;
        Ok(serde_json::to_vec(&proof)?)
    }

    async fn get_account_and_storage_proof_internal(
        &self,
        key: &str,
        address: &str,
        height: u64,
    ) -> Result<EthereumCombinedProof> {
        let proof = self.get_proof(key, address, height).await?;
        let proof_deserialized: EIP1186AccountProofResponse = serde_json::from_slice(&proof)?;
        let account_proof: Vec<Vec<u8>> = proof_deserialized
            .account_proof
            .iter()
            .map(|b| b.to_vec())
            .collect();
        let leaf_node_decoded: Vec<crate::eth_rlp::Bytes> = rlp_decode_bytes(
            proof_deserialized
                .account_proof
                .last()
                .context("Failed to get last account proof")?,
        )?;
        let stored_account = leaf_node_decoded
            .last()
            .context("Failed to extract leaf from account proof")?
            .to_vec();
        let account_proof =
            EthereumAccountProof::new(account_proof.clone(), hex::decode(address)?, stored_account);
        let raw_storage_proofs: Vec<(Vec<Vec<u8>>, JsonStorageKey)> = proof_deserialized
            .storage_proof
            .iter()
            .cloned()
            .map(|p| (p.proof.into_iter().map(|b| b.to_vec()).collect(), p.key))
            .collect();
        let first_storage_proof = raw_storage_proofs
            .first()
            .context("Failed to get first storage proof");
        let first_storage_proof = first_storage_proof?;
        let leaf_node_decoded: Vec<crate::eth_rlp::Bytes> = rlp_decode_bytes(
            &first_storage_proof
                .0
                .to_vec()
                .last()
                .context("Failed to get last storage proof")?
                .to_vec(),
        )?;
        let stored_value = leaf_node_decoded
            .last()
            .context("Failed to extract leaf from storage proof")?
            .to_vec();
        let storage_proof = EthereumStorageProof::new(
            first_storage_proof.0.clone(),
            first_storage_proof.1.as_b256().to_vec(),
            stored_value,
        );
        Ok(EthereumCombinedProof::new(account_proof, storage_proof))
    }

    /// Generates a proof for an account's balance within a contract (e.g., an ERC20 balance or internal accounting).
    /// This assumes the standard mapping(address => uint256) layout where the key is keccak256(abi.encode(address, slot)).
    pub async fn get_account_balance_proof(
        &self,
        contract_address: &str,
        account_address: &str,
        slot_index: u64,
        block_number: u64,
    ) -> Result<EthereumCombinedProof> {
        let address = alloy_primitives::Address::from_hex(account_address)?;
        let slot: U256 = U256::from(slot_index);
        let encoded_key = (address, slot).abi_encode();
        let keccak_key = digest_keccak(&encoded_key).to_vec();
        
        self.get_account_and_storage_proof_internal(
            &hex::encode(&keccak_key),
            contract_address,
            block_number,
        )
        .await
    }

    /// Generates a simple proof for a specific storage key.
    /// This is useful for proving global state variables like total supply or specific configuration slots.
    pub async fn get_simple_proof(
        &self,
        contract_address: &str,
        storage_key_hex: &str,
        block_number: u64,
    ) -> Result<EthereumSimpleProof> {
        let combined_proof = self.get_account_and_storage_proof_internal(
            storage_key_hex,
            contract_address,
            block_number,
        )
        .await?;
            
        Ok(EthereumSimpleProof::from_combined_proof(combined_proof))
    }
}

/// Verifies a Proof of Reserve proof against a state root.
/// This function checks both the account proof (against the state root) and the storage proof (against the account's storage root).
pub fn verify_reserve_proof(
    proof: &EthereumCombinedProof,
    state_root: &[u8],
) -> Result<bool> {
    // Verify account proof against state root
    if !proof.account_proof.verify(state_root)? {
        return Ok(false);
    }
    
    // Decode account to get storage root
    let account_decoded = EthereumAccount::rlp_decode(&proof.account_proof.value)?;
    
    // Verify storage proof against storage root
    proof.storage_proof.verify(&account_decoded.storage_root)
}

/// Verifies a Simple Proof of Reserve against a state root.
pub fn verify_simple_reserve_proof(
    proof: &EthereumSimpleProof,
    state_root: &[u8],
) -> Result<bool> {
    proof.verify(state_root)
}

#![cfg_attr(not(feature = "no-zkvm"), no_std)]
//! Ethereum-specific functionality for handling Merkle tree operations.
pub mod merkle_lib;
#[cfg(feature = "no-zkvm")]
pub mod proof_of_reserve;
pub mod eth_rlp;
pub mod eth_trie;

#[cfg(all(test, feature = "no-zkvm"))]
pub mod test_utils;

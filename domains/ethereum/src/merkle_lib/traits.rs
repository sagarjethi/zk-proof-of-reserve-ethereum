//! Core traits for Merkle proof verification.

use anyhow::Result;

/// A trait for types that can verify Merkle proofs against an expected root.
///
/// This trait provides the functionality to verify that a proof is valid
/// for a given Merkle root. It is used to ensure that the proof correctly
/// demonstrates the existence and value of a key in the Merkle tree.
pub trait MerkleVerifiable {
    /// Verifies the proof against the expected Merkle root.
    ///
    /// # Arguments
    /// * `root` - The expected Merkle root to verify against
    ///
    /// # Returns
    /// A boolean indicating whether the proof is valid for the given root
    ///
    /// # Note
    /// The verification process should check that:
    /// 1. The proof nodes form a valid path from the leaf to the root
    /// 2. The leaf node contains the expected key-value pair
    /// 3. The root hash matches the expected root
    fn verify(&self, root: &[u8]) -> Result<bool>;
}

/// A trait for types that can be decoded from RLP-encoded data.
pub trait RlpDecodable {
    fn rlp_decode(rlp: &[u8]) -> Result<Self>
    where
        Self: Sized;
}

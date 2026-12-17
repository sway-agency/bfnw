use crate::{AccountId, Amount, Signature, SignatureError, VerifyingKey};

const TRANSACTION_DOMAIN: &[u8] = b"bfnw/transaction/v0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub sender: VerifyingKey,
    pub recipient: AccountId,
    pub amount: Amount,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTransaction {
    transaction: Transaction,
    signature: Signature,
}

impl Transaction {
    #[must_use]
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(TRANSACTION_DOMAIN);
        bytes.push(self.sender.scheme().id());
        bytes.extend_from_slice(self.sender.as_bytes());
        bytes.extend_from_slice(self.recipient.as_bytes());
        bytes.extend_from_slice(&self.amount.to_be_bytes());
        bytes.extend_from_slice(&self.nonce.to_be_bytes());
        bytes
    }

    #[must_use]
    pub const fn into_signed(self, signature: Signature) -> SignedTransaction {
        SignedTransaction {
            transaction: self,
            signature,
        }
    }
}

impl SignedTransaction {
    #[must_use]
    pub const fn transaction(&self) -> &Transaction {
        &self.transaction
    }

    pub fn verify(&self) -> Result<(), SignatureError> {
        let message = self.transaction.signing_bytes();
        self.transaction.sender.verify(&message, &self.signature)
    }
}

#[cfg(test)]
mod tests;

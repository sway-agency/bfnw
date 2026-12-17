use crate::codec::{DecodeError, Reader, sha3};
use crate::signature::{ML_DSA_65_KEY_LEN, ML_DSA_65_SIGNATURE_LEN};
use crate::{AccountId, Amount, Signature, SignatureError, SignatureScheme, VerifyingKey};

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

    fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        reader.expect(TRANSACTION_DOMAIN)?;
        let scheme = reader.u8()?;
        if SignatureScheme::from_id(scheme).is_none() {
            return Err(DecodeError::UnknownScheme(scheme));
        }
        Ok(Self {
            sender: VerifyingKey::ml_dsa_65(reader.take(ML_DSA_65_KEY_LEN)?)?,
            recipient: AccountId::from_bytes(reader.array()?),
            amount: Amount::new(reader.u64()?),
            nonce: reader.u64()?,
        })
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

    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.transaction.signing_bytes();
        bytes.extend_from_slice(self.signature.as_bytes());
        bytes
    }

    #[must_use]
    pub fn hash(&self) -> [u8; 32] {
        sha3(&self.to_bytes())
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(bytes);
        let signed = Self::decode(&mut reader)?;
        reader.finish()?;
        Ok(signed)
    }

    pub(crate) fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let transaction = Transaction::decode(reader)?;
        let signature = Signature::ml_dsa_65(reader.take(ML_DSA_65_SIGNATURE_LEN)?)?;
        Ok(transaction.into_signed(signature))
    }
}

#[cfg(test)]
mod tests;

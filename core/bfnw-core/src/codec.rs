use thiserror::Error;

use crate::SignatureError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DecodeError {
    #[error("the bytes end too early")]
    Truncated,
    #[error("unexpected bytes after the end")]
    TrailingBytes,
    #[error("the bytes do not belong to this protocol")]
    WrongDomain,
    #[error("unknown signature scheme {0}")]
    UnknownScheme(u8),
    #[error("unknown tag {0}")]
    UnknownTag(u8),
    #[error("the text is not valid UTF-8")]
    InvalidText,
    #[error("too many items to encode")]
    TooManyItems,
    #[error(transparent)]
    Signature(#[from] SignatureError),
}

pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub(crate) fn take(&mut self, count: usize) -> Result<&'a [u8], DecodeError> {
        let (head, tail) = self
            .bytes
            .split_at_checked(count)
            .ok_or(DecodeError::Truncated)?;
        self.bytes = tail;
        Ok(head)
    }

    pub(crate) fn expect(&mut self, domain: &[u8]) -> Result<(), DecodeError> {
        if self.take(domain.len())? == domain {
            return Ok(());
        }
        Err(DecodeError::WrongDomain)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        self.take(N)?.try_into().map_err(|_| DecodeError::Truncated)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(u8::from_be_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    pub(crate) fn text(&mut self) -> Result<String, DecodeError> {
        let length = usize::try_from(self.u64()?).map_err(|_| DecodeError::Truncated)?;
        let bytes = self.take(length)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidText)
    }

    pub(crate) const fn finish(&self) -> Result<(), DecodeError> {
        if self.bytes.is_empty() {
            return Ok(());
        }
        Err(DecodeError::TrailingBytes)
    }
}

pub(crate) fn count_bytes(count: usize) -> Result<[u8; 4], DecodeError> {
    u32::try_from(count)
        .map(u32::to_be_bytes)
        .map_err(|_| DecodeError::TooManyItems)
}

pub(crate) fn sha3(bytes: &[u8]) -> [u8; 32] {
    libcrux_sha3::sha256(bytes)
}

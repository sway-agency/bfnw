use thiserror::Error;

use crate::codec::{DecodeError, Reader};

use super::sealed::{SEALED_HINTS_MAX, SealedKind};

pub const SWEET_MAX_CHARS: usize = 140;
pub const CAPTION_MAX_CHARS: usize = 2200;
pub const COMMENT_MAX_CHARS: usize = 300;

const PHOTO: u8 = 0;
const VIDEO: u8 = 1;
const SWEET: u8 = 2;
const STORY: u8 = 3;
const COMMENT: u8 = 4;
const SEALED: u8 = 5;
const NO_PHOTO: u8 = 0;
const HAS_PHOTO: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostBody {
    Photo {
        photo: [u8; 32],
        caption: String,
    },
    Video {
        video: [u8; 32],
        cover: [u8; 32],
        caption: String,
    },
    Sweet {
        text: String,
        photo: Option<[u8; 32]>,
    },
    Story {
        media: [u8; 32],
    },
    Comment {
        text: String,
    },
    Sealed {
        kind: SealedKind,
        commitment: [u8; 32],
        hints: Vec<[u8; 32]>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PostError {
    #[error("a sweet holds 1 to 140 characters")]
    SweetLength,
    #[error("a caption holds at most 2200 characters")]
    CaptionLength,
    #[error("a story cannot be reposted")]
    StoryRepost,
    #[error("a comment holds 1 to 300 characters")]
    CommentLength,
    #[error("a comment answers a post")]
    CommentWithoutPost,
    #[error("a private post cannot be reposted")]
    SealedRepost,
    #[error("a private post is sealed only once")]
    SealedTwice,
    #[error("a private post shows at most 2 media hashes")]
    TooManyHints,
}

impl PostBody {
    #[must_use]
    pub fn media(&self) -> Vec<[u8; 32]> {
        match self {
            Self::Photo { photo, .. } => vec![*photo],
            Self::Video { video, cover, .. } => vec![*video, *cover],
            Self::Sweet { photo, .. } => photo.iter().copied().collect(),
            Self::Story { media } => vec![*media],
            Self::Comment { .. } | Self::Sealed { .. } => Vec::new(),
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Photo { caption, .. } | Self::Video { caption, .. } => caption,
            Self::Sweet { text, .. } | Self::Comment { text } => text,
            Self::Story { .. } | Self::Sealed { .. } => "",
        }
    }

    #[must_use]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::Photo { .. } => PHOTO,
            Self::Video { .. } => VIDEO,
            Self::Sweet { .. } => SWEET,
            Self::Story { .. } => STORY,
            Self::Comment { .. } => COMMENT,
            Self::Sealed { .. } => SEALED,
        }
    }

    #[must_use]
    pub const fn content_kind(&self) -> u8 {
        match self {
            Self::Sealed { kind, .. } => kind.id(),
            _ => self.kind(),
        }
    }

    pub fn check(&self) -> Result<(), PostError> {
        let length = self.text().chars().count();
        match self {
            Self::Sweet { .. } if length == 0 || length > SWEET_MAX_CHARS => {
                Err(PostError::SweetLength)
            }
            Self::Photo { .. } | Self::Video { .. } if length > CAPTION_MAX_CHARS => {
                Err(PostError::CaptionLength)
            }
            Self::Comment { text } if text.trim().is_empty() || length > COMMENT_MAX_CHARS => {
                Err(PostError::CommentLength)
            }
            Self::Sealed { hints, .. } if hints.len() > SEALED_HINTS_MAX => {
                Err(PostError::TooManyHints)
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.push(self.kind());
        match self {
            Self::Photo { photo, caption } => {
                bytes.extend_from_slice(photo);
                encode_text(bytes, caption);
            }
            Self::Video {
                video,
                cover,
                caption,
            } => {
                bytes.extend_from_slice(video);
                bytes.extend_from_slice(cover);
                encode_text(bytes, caption);
            }
            Self::Sweet { text, photo } => {
                encode_text(bytes, text);
                match photo {
                    Some(photo) => {
                        bytes.push(HAS_PHOTO);
                        bytes.extend_from_slice(photo);
                    }
                    None => bytes.push(NO_PHOTO),
                }
            }
            Self::Story { media } => bytes.extend_from_slice(media),
            Self::Comment { text } => encode_text(bytes, text),
            Self::Sealed {
                kind,
                commitment,
                hints,
            } => encode_sealed(bytes, *kind, commitment, hints),
        }
    }

    pub(crate) fn decode(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match reader.u8()? {
            PHOTO => Ok(Self::Photo {
                photo: reader.array()?,
                caption: reader.text()?,
            }),
            VIDEO => Ok(Self::Video {
                video: reader.array()?,
                cover: reader.array()?,
                caption: reader.text()?,
            }),
            SWEET => {
                let text = reader.text()?;
                let photo = match reader.u8()? {
                    NO_PHOTO => None,
                    HAS_PHOTO => Some(reader.array()?),
                    other => return Err(DecodeError::UnknownTag(other)),
                };
                Ok(Self::Sweet { text, photo })
            }
            STORY => Ok(Self::Story {
                media: reader.array()?,
            }),
            COMMENT => Ok(Self::Comment {
                text: reader.text()?,
            }),
            SEALED => decode_sealed(reader),
            other => Err(DecodeError::UnknownTag(other)),
        }
    }
}

fn encode_sealed(bytes: &mut Vec<u8>, kind: SealedKind, commitment: &[u8; 32], hints: &[[u8; 32]]) {
    bytes.push(kind.id());
    bytes.extend_from_slice(commitment);
    bytes.push(u8::try_from(hints.len()).unwrap_or(u8::MAX));
    bytes.extend(hints.iter().flatten());
}

fn decode_sealed(reader: &mut Reader<'_>) -> Result<PostBody, DecodeError> {
    let id = reader.u8()?;
    let kind = SealedKind::from_id(id).ok_or(DecodeError::UnknownTag(id))?;
    let commitment = reader.array()?;
    let count = reader.u8()?;
    let hints = (0..count)
        .map(|_| reader.array())
        .collect::<Result<_, _>>()?;
    Ok(PostBody::Sealed {
        kind,
        commitment,
        hints,
    })
}

fn encode_text(bytes: &mut Vec<u8>, text: &str) {
    let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
}

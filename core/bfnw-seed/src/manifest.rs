use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub accounts: Vec<AccountSpec>,
    pub posts: Vec<PostSpec>,
    pub follows: Vec<FollowSpec>,
    #[serde(default)]
    pub reactions: Vec<ReactionSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ReactionSpec {
    pub post: PostRef,
    #[serde(default)]
    pub likes: Vec<u8>,
    #[serde(default)]
    pub comments: Vec<CommentSpec>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum PostRef {
    Index(usize),
    Id(String),
}

#[derive(Debug, Deserialize)]
pub struct CommentSpec {
    pub author: u8,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct AccountSpec {
    pub seed: u8,
    pub username: String,
    pub name: String,
    #[serde(default)]
    pub bio: String,
    pub avatar: Option<String>,
    #[serde(default)]
    pub private: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PostSpec {
    Photo {
        author: u8,
        file: String,
        text: String,
    },
    Video {
        author: u8,
        file: String,
        cover: String,
        text: String,
    },
    Sweet {
        author: u8,
        text: String,
        file: Option<String>,
    },
    Story {
        author: u8,
        file: String,
    },
}

#[derive(Debug, Deserialize)]
pub struct FollowSpec {
    pub from: u8,
    pub to: Target,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Seed(u8),
    Account(String),
}

impl PostSpec {
    pub const fn author(&self) -> u8 {
        match self {
            Self::Photo { author, .. }
            | Self::Video { author, .. }
            | Self::Sweet { author, .. }
            | Self::Story { author, .. } => *author,
        }
    }
}

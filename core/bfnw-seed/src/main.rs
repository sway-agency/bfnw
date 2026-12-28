use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bfnw_core::{
    AccountId, Post, PostBody, PostId, PostOrigin, ProfileCard, ProfileDetails, ProfileFace,
    Signature, content_hash, follow_message, profile_message,
};
use serde_json::json;
use thiserror::Error;

use crate::http::Client;
use crate::manifest::{AccountSpec, Manifest, PostSpec, Target};
use crate::persona::{Persona, hex, unhex};

mod http;
mod manifest;
mod persona;
mod reactions;

#[derive(Debug, Error)]
pub enum SeedError {
    #[error("unknown post {0}")]
    UnknownPost(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Server(String),
    #[error("randomness unavailable")]
    Randomness,
    #[error("usage: bfnw-seed <manifest.json> <assets dir>")]
    Usage,
    #[error("unknown persona {0}")]
    UnknownPersona(u8),
}

#[must_use]
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or_default()
}

fn main() -> Result<(), SeedError> {
    let mut args = std::env::args().skip(1);
    let manifest_path = args.next().ok_or(SeedError::Usage)?;
    let assets = PathBuf::from(args.next().ok_or(SeedError::Usage)?);
    let manifest: Manifest = serde_json::from_slice(&std::fs::read(manifest_path)?)?;
    let client = Client {
        address: std::env::var("BFNW_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8081".into()),
        network_key: std::env::var("BFNW_NETWORK_KEY").map_err(|_| SeedError::Usage)?,
    };
    let mut personas = BTreeMap::new();
    for spec in &manifest.accounts {
        let mut persona = Persona::from_seed(spec.seed)?;
        register(&client, &mut persona, spec, &assets)?;
        println!("{} {}", spec.name, persona.hex());
        if spec.private {
            println!(
                "{} is private but keeps an open face until seeding seals it",
                spec.name
            );
        }
        personas.insert(spec.seed, persona);
    }
    let mut published = Vec::new();
    for spec in &manifest.posts {
        let persona = personas
            .get(&spec.author())
            .ok_or(SeedError::UnknownPersona(spec.author()))?;
        published.push(publish(&client, persona, spec, &assets)?);
    }
    for follow in &manifest.follows {
        let persona = personas
            .get(&follow.from)
            .ok_or(SeedError::UnknownPersona(follow.from))?;
        let target = match &follow.to {
            Target::Seed(seed) => personas
                .get(seed)
                .map(|other| other.account)
                .ok_or(SeedError::UnknownPersona(*seed))?,
            Target::Account(text) => unhex(text)
                .and_then(|bytes| AccountId::from_slice(&bytes))
                .ok_or_else(|| SeedError::Server(format!("bad account {text}")))?,
        };
        let timestamp = now_ms();
        let message = follow_message(&persona.account, &target, true, timestamp);
        client.json(
            "/v0/follows",
            Some(&persona.token),
            &json!({ "followee": hex(target.as_bytes()), "follows": true,
                "timestamp_ms": timestamp, "signature": persona.sign_base64(&message)? }),
        )?;
    }
    for reaction in &manifest.reactions {
        reactions::react(&client, &personas, &published, reaction)?;
    }
    println!(
        "seeded {} accounts, {} posts",
        personas.len(),
        manifest.posts.len()
    );
    Ok(())
}

fn register(
    client: &Client,
    persona: &mut Persona,
    spec: &AccountSpec,
    assets: &Path,
) -> Result<(), SeedError> {
    let mut details = ProfileDetails {
        name: spec.name.clone(),
        bio: spec.bio.clone(),
        avatar: None,
    };
    persona.token = sign_profile(client, persona, &spec.username, &details)?;
    if let Some(avatar) = &spec.avatar {
        details.avatar = Some(upload(client, persona, &assets.join(avatar))?);
        persona.token = sign_profile(client, persona, &spec.username, &details)?;
    }
    Ok(())
}

fn sign_profile(
    client: &Client,
    persona: &Persona,
    username: &str,
    details: &ProfileDetails,
) -> Result<String, SeedError> {
    let card = ProfileCard {
        username: username.to_owned(),
        seal_key: persona.seal_key.clone(),
        face: ProfileFace::Open(details.clone()),
    };
    let timestamp = now_ms();
    let message = profile_message(&persona.account, &card, timestamp);
    let response = client.json(
        "/v0/social/profile",
        None,
        &json!({ "social_key": STANDARD.encode(persona.key.as_bytes()),
            "username": card.username, "seal_key": hex(&card.seal_key),
            "name": details.name, "bio": details.bio,
            "avatar": details.avatar.as_ref().map(|avatar| hex(avatar)),
            "timestamp_ms": timestamp, "signature": persona.sign_base64(&message)? }),
    )?;
    response["token"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| SeedError::Server("no token".to_owned()))
}

fn upload(client: &Client, persona: &Persona, file: &Path) -> Result<[u8; 32], SeedError> {
    let bytes = std::fs::read(file)?;
    let mime = match file.extension().and_then(|extension| extension.to_str()) {
        Some("mp4") => "video/mp4",
        Some("png") => "image/png",
        _ => "image/jpeg",
    };
    client.post("/v0/media", mime, Some(&persona.token), &bytes)?;
    Ok(content_hash(&bytes))
}

fn publish(
    client: &Client,
    persona: &Persona,
    spec: &PostSpec,
    assets: &Path,
) -> Result<PostId, SeedError> {
    let mut file = |name: &str| upload(client, persona, &assets.join(name));
    let (body, origin) = match spec {
        PostSpec::Photo {
            file: name, text, ..
        } => (
            PostBody::Photo {
                photo: file(name)?,
                caption: text.clone(),
            },
            PostOrigin::Captured,
        ),
        PostSpec::Video {
            file: name,
            cover,
            text,
            ..
        } => (
            PostBody::Video {
                video: file(name)?,
                cover: file(cover)?,
                caption: text.clone(),
            },
            PostOrigin::Captured,
        ),
        PostSpec::Sweet {
            text, file: name, ..
        } => (
            PostBody::Sweet {
                text: text.clone(),
                photo: name.as_deref().map(&mut file).transpose()?,
            },
            PostOrigin::Typed,
        ),
        PostSpec::Story { file: name, .. } => {
            (PostBody::Story { media: file(name)? }, PostOrigin::Captured)
        }
    };
    send_post(client, persona, body, origin, None)
}

pub fn send_post(
    client: &Client,
    persona: &Persona,
    body: PostBody,
    origin: PostOrigin,
    parent: Option<PostId>,
) -> Result<PostId, SeedError> {
    let post = Post {
        author: persona.key.clone(),
        body,
        origin,
        parent,
        created_ms: now_ms(),
    };
    let signature = Signature::ml_dsa_65(&persona.sign(&post.signing_bytes())?)
        .map_err(|error| SeedError::Server(error.to_string()))?;
    let signed = post.into_signed(signature);
    client.json(
        "/v0/posts",
        Some(&persona.token),
        &json!({ "post": STANDARD.encode(signed.to_bytes()) }),
    )?;
    Ok(signed.id())
}

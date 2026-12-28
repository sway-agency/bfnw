use std::collections::BTreeMap;

use bfnw_core::{PostBody, PostId, PostOrigin, like_message};
use serde_json::json;

use crate::http::Client;
use crate::manifest::{PostRef, ReactionSpec};
use crate::persona::{Persona, hex, unhex};
use crate::{SeedError, now_ms, send_post};

pub fn react(
    client: &Client,
    personas: &BTreeMap<u8, Persona>,
    published: &[PostId],
    reaction: &ReactionSpec,
) -> Result<(), SeedError> {
    let post = resolve(published, &reaction.post)?;
    let persona = |seed: u8| personas.get(&seed).ok_or(SeedError::UnknownPersona(seed));
    for seed in &reaction.likes {
        like(client, persona(*seed)?, &post)?;
    }
    for comment in &reaction.comments {
        let body = PostBody::Comment {
            text: comment.text.clone(),
        };
        send_post(
            client,
            persona(comment.author)?,
            body,
            PostOrigin::Typed,
            Some(post),
        )?;
    }
    Ok(())
}

fn resolve(published: &[PostId], post: &PostRef) -> Result<PostId, SeedError> {
    match post {
        PostRef::Index(index) => published
            .get(*index)
            .copied()
            .ok_or_else(|| SeedError::UnknownPost(index.to_string())),
        PostRef::Id(text) => unhex(text)
            .and_then(|bytes| PostId::from_slice(&bytes))
            .ok_or_else(|| SeedError::UnknownPost(text.clone())),
    }
}

fn like(client: &Client, persona: &Persona, post: &PostId) -> Result<(), SeedError> {
    let timestamp = now_ms();
    let message = like_message(&persona.account, post, true, timestamp);
    client.json(
        "/v0/likes",
        Some(&persona.token),
        &json!({ "post": hex(post.as_bytes()), "likes": true,
            "timestamp_ms": timestamp, "signature": persona.sign_base64(&message)? }),
    )?;
    Ok(())
}

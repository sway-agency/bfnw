const FRESHNESS_MS: u64 = 300_000;

pub fn check(
    now_ms: u64,
    signed_at_ms: u64,
    last_update_ms: Option<u64>,
) -> Result<(), &'static str> {
    if now_ms.abs_diff(signed_at_ms) > FRESHNESS_MS {
        return Err("stale_signature");
    }
    if last_update_ms.is_some_and(|last| signed_at_ms <= last) {
        return Err("replayed_signature");
    }
    Ok(())
}

#[cfg(test)]
mod tests;

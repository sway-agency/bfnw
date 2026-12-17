use crate::error::ServerError;

pub fn sample(mut candidates: Vec<String>, size: usize) -> Result<Vec<String>, ServerError> {
    let size = size.min(candidates.len());
    for index in 0..size {
        let remaining = candidates.len().saturating_sub(index);
        let offset = random_below(remaining)?;
        candidates.swap(index, index.saturating_add(offset));
    }
    candidates.truncate(size);
    Ok(candidates)
}

pub fn quorum(committee_size: usize) -> usize {
    committee_size
        .saturating_mul(2)
        .saturating_add(2)
        .checked_div(3)
        .unwrap_or(committee_size)
}

fn random_below(bound: usize) -> Result<usize, ServerError> {
    let value = getrandom::u64().map_err(|_| ServerError::Randomness)?;
    let bound = u64::try_from(bound).map_err(|_| ServerError::Randomness)?;
    usize::try_from(value.checked_rem(bound).unwrap_or(0)).map_err(|_| ServerError::Randomness)
}

#[cfg(test)]
mod tests;

use image::imageops::FilterType;

const WIDTH: u32 = 9;
const HEIGHT: u32 = 8;

pub fn fingerprint(bytes: &[u8]) -> Option<u64> {
    let small = image::load_from_memory(bytes)
        .ok()?
        .resize_exact(WIDTH, HEIGHT, FilterType::Triangle)
        .to_luma8();
    let mut hash = 0_u64;
    for y in 0..HEIGHT {
        for x in 1..WIDTH {
            let brighter = small.get_pixel(x.saturating_sub(1), y)[0] > small.get_pixel(x, y)[0];
            hash = hash.rotate_left(1) | u64::from(brighter);
        }
    }
    Some(hash)
}

pub const fn distance(first: u64, second: u64) -> u32 {
    (first ^ second).count_ones()
}

pub const fn to_column(fingerprint: u64) -> i64 {
    i64::from_ne_bytes(fingerprint.to_ne_bytes())
}

pub const fn from_column(column: i64) -> u64 {
    u64::from_ne_bytes(column.to_ne_bytes())
}

#[cfg(test)]
mod tests;

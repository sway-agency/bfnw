use image::codecs::jpeg::JpegEncoder;
use image::{ImageBuffer, Rgb, RgbImage};

use super::{distance, fingerprint, to_column};

fn scene(width: u32, height: u32, other: bool) -> RgbImage {
    ImageBuffer::from_fn(width, height, |x, y| {
        if other {
            let tile = (x / 90)
                .wrapping_mul(73)
                .wrapping_add((y / 70).wrapping_mul(151));
            let level = u8::try_from(tile % 256).unwrap_or(0);
            return Rgb([level, level, level]);
        }
        let across = x.wrapping_mul(255).checked_div(width).unwrap_or(0);
        let down = y.wrapping_mul(64).checked_div(height).unwrap_or(0);
        let ramp = across.wrapping_add(down);
        let shade = u8::try_from(ramp.min(255)).unwrap_or(0);
        let reach = (height / 4).pow(2);
        let spot = x
            .abs_diff(width / 3)
            .pow(2)
            .wrapping_add(y.abs_diff(height / 2).pow(2));
        let level = if spot < reach {
            u8::MAX.wrapping_sub(shade)
        } else {
            shade
        };
        Rgb([level, level / 2, 40])
    })
}

fn jpeg(image: &RgbImage, quality: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, quality)
        .encode_image(image)
        .unwrap_or_else(|e| unreachable!("{e}"));
    bytes
}

#[test]
fn recognises_a_photo_after_recompression_and_resizing() {
    let original = scene(800, 600, false);
    let smaller =
        image::imageops::resize(&original, 400, 300, image::imageops::FilterType::Triangle);
    let first = fingerprint(&jpeg(&original, 95));
    let copy = fingerprint(&jpeg(&smaller, 35));
    assert!(matches!((first, copy), (Some(a), Some(b)) if distance(a, b) <= 6));
}

#[test]
fn tells_two_different_photos_apart() {
    let first = fingerprint(&jpeg(&scene(800, 600, false), 90));
    let other = fingerprint(&jpeg(&scene(800, 600, true), 90));
    assert!(matches!((first, other), (Some(a), Some(b)) if distance(a, b) > 12));
}

#[test]
fn ignores_bytes_that_are_not_an_image() {
    assert_eq!(fingerprint(b"hello"), None);
}

#[test]
fn stores_any_fingerprint_in_a_signed_column() {
    assert_eq!(to_column(u64::MAX), -1);
}

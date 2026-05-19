//! Deterministic colour assignment from a curated dark palette.

use crate::color::Rgba;
use siphasher::sip::SipHasher13;
use std::hash::{Hash, Hasher};

/// 16 dark backgrounds, chosen for both readability under terminal text and
/// visual distinctness from each other. Each channel is quantised to one of
/// three levels (L=0x18, M=0x27, H=0x3E) and the 16 entries span the cube
/// edges + neutrals so adjacent palette entries are perceptually
/// distinguishable. M and H were darkened ~30% from the original 0x38/0x58
/// to feel less saturated; L is unchanged so the dynamic range survives.
/// Alpha is FF; consumers may override if/when Zellij gains alpha support.
pub const PALETTE: [Rgba; 16] = [
    Rgba { r: 0x3E, g: 0x18, b: 0x18, a: 0xFF }, // red
    Rgba { r: 0x3E, g: 0x27, b: 0x18, a: 0xFF }, // amber
    Rgba { r: 0x3E, g: 0x3E, b: 0x18, a: 0xFF }, // yellow
    Rgba { r: 0x27, g: 0x3E, b: 0x18, a: 0xFF }, // lime
    Rgba { r: 0x18, g: 0x3E, b: 0x18, a: 0xFF }, // green
    Rgba { r: 0x18, g: 0x3E, b: 0x27, a: 0xFF }, // mint
    Rgba { r: 0x18, g: 0x3E, b: 0x3E, a: 0xFF }, // cyan
    Rgba { r: 0x18, g: 0x27, b: 0x3E, a: 0xFF }, // sky
    Rgba { r: 0x18, g: 0x18, b: 0x3E, a: 0xFF }, // blue
    Rgba { r: 0x27, g: 0x18, b: 0x3E, a: 0xFF }, // purple
    Rgba { r: 0x3E, g: 0x18, b: 0x3E, a: 0xFF }, // magenta
    Rgba { r: 0x3E, g: 0x18, b: 0x27, a: 0xFF }, // rose
    Rgba { r: 0x27, g: 0x27, b: 0x27, a: 0xFF }, // grey
    Rgba { r: 0x3E, g: 0x27, b: 0x27, a: 0xFF }, // salmon
    Rgba { r: 0x27, g: 0x3E, b: 0x27, a: 0xFF }, // sage
    Rgba { r: 0x27, g: 0x27, b: 0x3E, a: 0xFF }, // periwinkle
];

const HASH_KEY_0: u64 = 0x5A5A_5A5A_5A5A_5A5A;
const HASH_KEY_1: u64 = 0xA5A5_A5A5_A5A5_A5A5;

/// Hash a context key string and pick a palette entry deterministically.
pub fn deterministic_color(key: &str) -> Rgba {
    let mut hasher = SipHasher13::new_with_keys(HASH_KEY_0, HASH_KEY_1);
    key.hash(&mut hasher);
    let idx = (hasher.finish() as usize) % PALETTE.len();
    PALETTE[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_has_16_entries() {
        assert_eq!(PALETTE.len(), 16);
    }

    #[test]
    fn same_key_same_color() {
        let a = deterministic_color("hal/~/Projects/foo");
        let b = deterministic_color("hal/~/Projects/foo");
        assert_eq!(a, b);
    }

    #[test]
    fn different_keys_likely_different_colors() {
        // Not guaranteed, but for these specific keys the hash differs.
        let a = deterministic_color("hal/~");
        let b = deterministic_color("halbuntu/~");
        assert_ne!(a, b);
    }

    #[test]
    fn all_palette_entries_are_dark() {
        for c in PALETTE {
            let max = c.r.max(c.g).max(c.b);
            assert!(max <= 0x60, "palette entry too bright: {:?}", c);
        }
    }

    #[test]
    fn palette_entries_are_visually_distinct() {
        // Every pair of palette colours must have squared Euclidean distance
        // ≥ 15² = 225 so they are clearly distinguishable as backgrounds.
        // The bound matches the minimum quantisation step in the new
        // (darkened) palette: adjacent levels are L=0x18 → M=0x27, a gap of
        // 15 per channel.
        for i in 0..PALETTE.len() {
            for j in (i + 1)..PALETTE.len() {
                let a = PALETTE[i];
                let b = PALETTE[j];
                let dr = a.r as i32 - b.r as i32;
                let dg = a.g as i32 - b.g as i32;
                let db = a.b as i32 - b.b as i32;
                let d2 = dr * dr + dg * dg + db * db;
                assert!(
                    d2 >= 15 * 15,
                    "palette[{i}] {:?} and palette[{j}] {:?} too close: d^2={d2}",
                    a, b
                );
            }
        }
    }
}

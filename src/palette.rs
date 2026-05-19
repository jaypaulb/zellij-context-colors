//! Deterministic colour assignment from a curated dark palette.

use crate::color::Rgba;
use siphasher::sip::SipHasher13;
use std::hash::{Hash, Hasher};

/// 16 muted dark backgrounds chosen for readability under terminal text.
/// Alpha is FF; consumers may override if/when Zellij gains alpha support.
pub const PALETTE: [Rgba; 16] = [
    Rgba { r: 0x2A, g: 0x1F, b: 0x3D, a: 0xFF }, // deep purple
    Rgba { r: 0x1F, g: 0x2A, b: 0x3D, a: 0xFF }, // deep blue
    Rgba { r: 0x1F, g: 0x3D, b: 0x2A, a: 0xFF }, // deep green
    Rgba { r: 0x3D, g: 0x2A, b: 0x1F, a: 0xFF }, // deep brown
    Rgba { r: 0x3D, g: 0x1F, b: 0x2A, a: 0xFF }, // deep maroon
    Rgba { r: 0x1F, g: 0x3D, b: 0x3D, a: 0xFF }, // deep teal
    Rgba { r: 0x3D, g: 0x3D, b: 0x1F, a: 0xFF }, // deep olive
    Rgba { r: 0x2F, g: 0x1F, b: 0x3D, a: 0xFF }, // purple-blue
    Rgba { r: 0x3D, g: 0x2F, b: 0x1F, a: 0xFF }, // rust
    Rgba { r: 0x1F, g: 0x3D, b: 0x2F, a: 0xFF }, // forest
    Rgba { r: 0x3D, g: 0x1F, b: 0x3D, a: 0xFF }, // plum
    Rgba { r: 0x1F, g: 0x2F, b: 0x3D, a: 0xFF }, // steel
    Rgba { r: 0x3D, g: 0x3D, b: 0x2F, a: 0xFF }, // mustard
    Rgba { r: 0x2F, g: 0x3D, b: 0x1F, a: 0xFF }, // moss
    Rgba { r: 0x3D, g: 0x2F, b: 0x3D, a: 0xFF }, // mauve
    Rgba { r: 0x2F, g: 0x1F, b: 0x2F, a: 0xFF }, // eggplant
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
            assert!(max <= 0x4F, "palette entry too bright: {:?}", c);
        }
    }
}

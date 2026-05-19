//! 32-bit RGBA color with #RRGGBBAA parsing.

use serde::{Deserialize, Serialize, Deserializer, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }

impl Rgba {
    pub fn parse(s: &str) -> Result<Self, String> {
        let s = s.trim_start_matches('#');
        if s.len() != 8 {
            return Err(format!("expected #RRGGBBAA (8 hex digits), got {} chars", s.len()));
        }
        let bytes = u32::from_str_radix(s, 16).map_err(|e| e.to_string())?;
        Ok(Self {
            r: ((bytes >> 24) & 0xFF) as u8,
            g: ((bytes >> 16) & 0xFF) as u8,
            b: ((bytes >> 8) & 0xFF) as u8,
            a: (bytes & 0xFF) as u8,
        })
    }

    pub fn format(self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
    }

    /// 6-digit RGB hex for `set_pane_color` (alpha dropped).
    pub fn to_rgb_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl Serialize for Rgba {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.format())
    }
}

impl<'de> Deserialize<'de> for Rgba {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_rgba() {
        let c = Rgba::parse("#123456FF").unwrap();
        assert_eq!(c, Rgba { r: 0x12, g: 0x34, b: 0x56, a: 0xFF });
    }

    #[test]
    fn parses_without_hash_prefix() {
        let c = Rgba::parse("AA3311FF").unwrap();
        assert_eq!(c, Rgba { r: 0xAA, g: 0x33, b: 0x11, a: 0xFF });
    }

    #[test]
    fn rejects_short_input() {
        assert!(Rgba::parse("#FFF").is_err());
        assert!(Rgba::parse("#123456").is_err());
    }

    #[test]
    fn rejects_non_hex() {
        assert!(Rgba::parse("#GGGGGGGG").is_err());
    }

    #[test]
    fn formats_round_trip() {
        let c = Rgba { r: 0x12, g: 0x34, b: 0x56, a: 0xFF };
        assert_eq!(c.format(), "#123456FF");
        assert_eq!(Rgba::parse(&c.format()).unwrap(), c);
    }

    #[test]
    fn to_rgb_hex_drops_alpha() {
        let c = Rgba { r: 0x12, g: 0x34, b: 0x56, a: 0x80 };
        assert_eq!(c.to_rgb_hex(), "#123456");
    }
}

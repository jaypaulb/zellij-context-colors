use crate::color::Rgba;

/// Parse a `zctx` pipe payload of the form `"set #RRGGBBAA pane=N"`.
/// Returns `(color, pane_id)` on success, `None` on any parse failure.
pub(crate) fn parse_zctx_payload(payload: &str) -> Option<(Rgba, u32)> {
    // "set #RRGGBBAA pane=N"
    let mut parts = payload.split_whitespace();
    if parts.next()? != "set" { return None; }
    let color = Rgba::parse(parts.next()?).ok()?;
    let pane_kv = parts.next()?;
    let pane_id = pane_kv.strip_prefix("pane=")?.parse::<u32>().ok()?;
    Some((color, pane_id))
}

#[cfg(test)]
mod pipe_payload_tests {
    use super::*;

    #[test]
    fn parses_well_formed() {
        let (c, id) = parse_zctx_payload("set #AABBCCFF pane=7").unwrap();
        assert_eq!(c, Rgba::parse("#AABBCCFF").unwrap());
        assert_eq!(id, 7);
    }

    #[test]
    fn rejects_missing_pane() {
        assert!(parse_zctx_payload("set #AABBCCFF").is_none());
    }

    #[test]
    fn rejects_bad_color() {
        assert!(parse_zctx_payload("set FF pane=1").is_none());
    }

    #[test]
    fn rejects_bad_verb() {
        assert!(parse_zctx_payload("paint #AABBCCFF pane=1").is_none());
    }
}

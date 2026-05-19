//! Context key: "{host}/{cwd}" used to look up colors.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContextKey {
    pub host: String,
    pub cwd:  String,
}

impl ContextKey {
    pub fn new(host: impl Into<String>, cwd: impl Into<String>) -> Self {
        Self { host: host.into(), cwd: cwd.into() }
    }

    /// Normalise a path: tilde-replace HOME, drop trailing slashes (except "/" and "~").
    pub fn normalise_cwd(path: &str, home: &str) -> String {
        let p = if path == home {
            "~".to_string()
        } else if let Some(rest) = path.strip_prefix(&format!("{home}/")) {
            format!("~/{rest}")
        } else {
            path.to_string()
        };
        if p.len() > 1 && p.ends_with('/') {
            p.trim_end_matches('/').to_string()
        } else {
            p
        }
    }
}

impl fmt::Display for ContextKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.host, self.cwd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_host_slash_cwd() {
        let k = ContextKey::new("hal", "~/Projects/foo");
        assert_eq!(k.to_string(), "hal/~/Projects/foo");
    }

    #[test]
    fn normalises_home_to_tilde() {
        assert_eq!(ContextKey::normalise_cwd("/home/jaypaulb", "/home/jaypaulb"), "~");
    }

    #[test]
    fn normalises_subdir_of_home() {
        assert_eq!(
            ContextKey::normalise_cwd("/home/jaypaulb/Projects/foo", "/home/jaypaulb"),
            "~/Projects/foo"
        );
    }

    #[test]
    fn leaves_unrelated_paths_alone() {
        assert_eq!(ContextKey::normalise_cwd("/etc/hosts", "/home/jaypaulb"), "/etc/hosts");
    }

    #[test]
    fn drops_trailing_slash() {
        assert_eq!(
            ContextKey::normalise_cwd("/home/jaypaulb/Projects/foo/", "/home/jaypaulb"),
            "~/Projects/foo"
        );
    }

    #[test]
    fn preserves_root_slash() {
        assert_eq!(ContextKey::normalise_cwd("/", "/home/jaypaulb"), "/");
    }
}

//! Per-pane state and the transitions that derive a context key.

use crate::color::Rgba;
use crate::context_key::ContextKey;
use crate::ssh_parser::parse_ssh_target;

#[derive(Debug, Clone)]
pub struct PaneContext {
    pub host: String,
    pub cwd:  String,
    pub local_host: String,
    pub in_ssh: bool,
    pub local_cwd: Option<String>,
    pub last_color: Option<Rgba>,
}

impl PaneContext {
    pub fn new(local_host: String, cwd: String) -> Self {
        Self {
            host: local_host.clone(),
            cwd,
            local_host,
            in_ssh: false,
            local_cwd: None,
            last_color: None,
        }
    }

    pub fn key(&self) -> ContextKey {
        ContextKey::new(&self.host, &self.cwd)
    }

    /// CwdChanged event: update cwd. (Caller has already normalised it.)
    pub fn on_cwd_changed(&mut self, new_cwd: String) {
        self.cwd = new_cwd;
    }

    /// CommandChanged event: run the SSH-detection state machine.
    pub fn on_command_changed(&mut self, argv: &[String]) {
        match parse_ssh_target(argv) {
            Some(target) => {
                if !self.in_ssh {
                    self.local_cwd = Some(self.cwd.clone());
                }
                self.host = target;
                self.cwd = "~".to_string();
                self.in_ssh = true;
            }
            None if argv.first().map(String::as_str) == Some("ssh") => {
                // ssh with no parseable target: host=?, cwd=~
                if !self.in_ssh {
                    self.local_cwd = Some(self.cwd.clone());
                }
                self.host = "?".to_string();
                self.cwd = "~".to_string();
                self.in_ssh = true;
            }
            None => {
                if self.in_ssh {
                    self.host = self.local_host.clone();
                    self.cwd = self.local_cwd.take().unwrap_or_else(|| "~".to_string());
                    self.in_ssh = false;
                }
                // Otherwise: not ssh, not in ssh — leave key alone.
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn starts_with_local_host_and_given_cwd() {
        let ctx = PaneContext::new("halbuntu".into(), "~/Projects/foo".into());
        assert_eq!(ctx.key().to_string(), "halbuntu/~/Projects/foo");
        assert!(!ctx.in_ssh);
    }

    #[test]
    fn cwd_change_updates_key() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~".into());
        ctx.on_cwd_changed("~/Projects/bar".into());
        assert_eq!(ctx.key().to_string(), "halbuntu/~/Projects/bar");
    }

    #[test]
    fn ssh_entry_stashes_local_cwd_and_resets() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~/Projects/foo".into());
        ctx.on_command_changed(&argv(&["ssh", "hal"]));
        assert!(ctx.in_ssh);
        assert_eq!(ctx.key().to_string(), "hal/~");
        assert_eq!(ctx.local_cwd.as_deref(), Some("~/Projects/foo"));
    }

    #[test]
    fn ssh_exit_restores_local_cwd() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~/Projects/foo".into());
        ctx.on_command_changed(&argv(&["ssh", "hal"]));
        ctx.on_command_changed(&argv(&["bash"]));
        assert!(!ctx.in_ssh);
        assert_eq!(ctx.key().to_string(), "halbuntu/~/Projects/foo");
        assert!(ctx.local_cwd.is_none());
    }

    #[test]
    fn cwd_changed_inside_ssh_updates_remote_cwd() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~/Projects/foo".into());
        ctx.on_command_changed(&argv(&["ssh", "hal"]));
        ctx.on_cwd_changed("~/work/proj".into()); // OSC 7 from remote
        assert_eq!(ctx.key().to_string(), "hal/~/work/proj");
    }

    #[test]
    fn non_ssh_command_doesnt_change_key_when_local() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~/Projects/foo".into());
        let before = ctx.key().to_string();
        ctx.on_command_changed(&argv(&["vim", "file.rs"]));
        ctx.on_command_changed(&argv(&["cly"]));
        ctx.on_command_changed(&argv(&["cargo", "build"]));
        assert_eq!(ctx.key().to_string(), before);
        assert!(!ctx.in_ssh);
    }

    #[test]
    fn ssh_with_no_target_uses_question_mark() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~".into());
        ctx.on_command_changed(&argv(&["ssh"]));
        assert!(ctx.in_ssh);
        assert_eq!(ctx.key().to_string(), "?/~");
    }

    #[test]
    fn ssh_user_at_host_form() {
        let mut ctx = PaneContext::new("halbuntu".into(), "~".into());
        ctx.on_command_changed(&argv(&["ssh", "jp@hal"]));
        assert_eq!(ctx.key().to_string(), "hal/~");
    }
}

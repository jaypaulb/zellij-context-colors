//! Parse the target hostname out of an `ssh ...` argv.

/// OpenSSH options that take a value as the next argv element.
const SSH_OPTS_WITH_VALUE: &[&str] = &[
    "-J", "-p", "-P", "-i", "-l", "-F", "-L", "-R", "-D", "-W", "-w",
    "-o", "-b", "-c", "-e", "-m", "-O", "-Q", "-S", "-B", "-E", "-I",
];

/// Returns the target host of an `ssh` invocation, with any `user@` prefix stripped.
/// Returns `None` if no target argument can be found.
pub fn parse_ssh_target(argv: &[String]) -> Option<String> {
    if argv.first().map(String::as_str) != Some("ssh") {
        return None;
    }

    let mut i = 1;
    while i < argv.len() {
        let arg = &argv[i];
        if SSH_OPTS_WITH_VALUE.contains(&arg.as_str()) {
            i += 2;
            continue;
        }
        if arg.starts_with('-') {
            i += 1;
            continue;
        }
        let target = arg.split_once('@').map(|(_, h)| h).unwrap_or(arg);
        return Some(target.to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn simple_host() {
        assert_eq!(parse_ssh_target(&argv(&["ssh", "hal"])).as_deref(), Some("hal"));
    }

    #[test]
    fn strips_user_prefix() {
        assert_eq!(parse_ssh_target(&argv(&["ssh", "jaypaul@hal"])).as_deref(), Some("hal"));
    }

    #[test]
    fn skips_port_option() {
        assert_eq!(parse_ssh_target(&argv(&["ssh", "-p", "2222", "hal"])).as_deref(), Some("hal"));
    }

    #[test]
    fn skips_jumphost_option() {
        assert_eq!(
            parse_ssh_target(&argv(&["ssh", "-J", "jump", "hal"])).as_deref(),
            Some("hal")
        );
    }

    #[test]
    fn skips_combined_options() {
        assert_eq!(
            parse_ssh_target(&argv(&["ssh", "-tt", "-p", "22", "-i", "key.pem", "jp@hal"])).as_deref(),
            Some("hal")
        );
    }

    #[test]
    fn skips_tag_option() {
        assert_eq!(
            parse_ssh_target(&argv(&["ssh", "-P", "prod", "hal"])).as_deref(),
            Some("hal")
        );
    }

    #[test]
    fn skips_tun_option() {
        assert_eq!(
            parse_ssh_target(&argv(&["ssh", "-w", "0:1", "hal"])).as_deref(),
            Some("hal")
        );
    }

    #[test]
    fn no_target_returns_none() {
        assert_eq!(parse_ssh_target(&argv(&["ssh"])), None);
        assert_eq!(parse_ssh_target(&argv(&["ssh", "-V"])), None);
    }

    #[test]
    fn not_ssh_returns_none() {
        assert_eq!(parse_ssh_target(&argv(&["mosh", "hal"])), None);
        assert_eq!(parse_ssh_target(&argv(&["ssh-keygen", "-t", "ed25519"])), None);
    }

    #[test]
    fn ignores_extra_args_after_target() {
        // After we find the target, any remaining argv is the remote command.
        assert_eq!(
            parse_ssh_target(&argv(&["ssh", "hal", "ls", "-la"])).as_deref(),
            Some("hal")
        );
    }
}

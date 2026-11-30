use std::os::unix::process::CommandExt;
use std::process::Command;

use anyhow::{Context, Result, bail};

pub fn parse_sessions(output: &str) -> Vec<String> {
    output
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

pub fn parse_exited_sessions(output: &str) -> Vec<String> {
    output
        .lines()
        .filter(|line| line.trim_end().ends_with("(EXITED - attach to resurrect)"))
        .filter_map(|line| {
            line.rsplit_once(" [Created ")
                .map(|(name, _)| name.to_string())
        })
        .collect()
}

pub fn build_create_args(name: &str) -> Vec<String> {
    vec!["--session".to_string(), name.to_string()]
}

pub fn build_attach_args(name: &str) -> Vec<String> {
    vec!["attach".to_string(), name.to_string()]
}

pub fn build_delete_args(name: &str) -> Vec<String> {
    vec![
        "delete-session".to_string(),
        "-f".to_string(),
        name.to_string(),
    ]
}

pub fn build_prune_args() -> Vec<String> {
    vec!["delete-all-sessions".to_string(), "-y".to_string()]
}

pub fn list_sessions() -> Result<Vec<String>> {
    Ok(parse_sessions(&run_list_sessions(&["--short"])?))
}

pub fn list_exited_sessions() -> Result<Vec<String>> {
    Ok(parse_exited_sessions(&run_list_sessions(&[])?))
}

fn run_list_sessions(extra_args: &[&str]) -> Result<String> {
    let output = Command::new("zellij")
        .arg("list-sessions")
        .args(extra_args)
        .arg("--no-formatting")
        .output()
        .context("Failed to run zellij. Is it installed?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("No active zellij sessions found") {
            return Ok(String::new());
        }
        bail!("zellij list-sessions failed: {stderr}");
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Creates a new Zellij session via `Command::exec()`, which replaces the
/// current process with Zellij on success. This means the function never
/// returns `Ok(())` — it only returns `Err` if the exec fails. Callers
/// should treat the `Result<()>` as representing only the error path.
pub fn create_session(name: &str) -> Result<()> {
    let err = Command::new("zellij").args(build_create_args(name)).exec();
    bail!("Failed to exec zellij: {err}");
}

pub fn create_session_with_dir(name: &str, cwd: &std::path::Path) -> Result<()> {
    let err = Command::new("zellij")
        .current_dir(cwd)
        .args(build_create_args(name))
        .exec();
    bail!("Failed to exec zellij: {err}");
}

/// Attaches to an existing Zellij session via `Command::exec()`, which
/// replaces the current process with Zellij on success. This means the
/// function never returns `Ok(())` — it only returns `Err` if the exec
/// fails. Callers should treat the `Result<()>` as representing only the
/// error path.
pub fn attach_session(name: &str) -> Result<()> {
    let err = Command::new("zellij").args(build_attach_args(name)).exec();
    bail!("Failed to exec zellij: {err}");
}

pub fn delete_session(name: &str) -> Result<()> {
    let status = Command::new("zellij")
        .args(build_delete_args(name))
        .status()
        .context("Failed to run zellij delete-session")?;

    if !status.success() {
        bail!("Failed to delete session '{name}'");
    }

    Ok(())
}

pub fn prune_sessions() -> Result<()> {
    let status = Command::new("zellij")
        .args(build_prune_args())
        .status()
        .context("Failed to run zellij delete-all-sessions")?;

    if !status.success() {
        bail!("Failed to prune sessions");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sessions_returns_session_names() {
        let output = "my-project\ndev-server\ndotfiles\n";
        let sessions = parse_sessions(output);
        assert_eq!(sessions, vec!["my-project", "dev-server", "dotfiles"]);
    }

    #[test]
    fn parse_sessions_trims_whitespace() {
        let output = "  my-project  \n  dev-server  \n";
        let sessions = parse_sessions(output);
        assert_eq!(sessions, vec!["my-project", "dev-server"]);
    }

    #[test]
    fn parse_sessions_skips_empty_lines() {
        let output = "my-project\n\n\ndev-server\n";
        let sessions = parse_sessions(output);
        assert_eq!(sessions, vec!["my-project", "dev-server"]);
    }

    #[test]
    fn parse_sessions_returns_empty_for_empty_input() {
        let sessions = parse_sessions("");
        assert!(sessions.is_empty());
    }

    #[test]
    fn build_create_args_returns_correct_args() {
        let args = build_create_args("my-session");
        assert_eq!(args, vec!["--session", "my-session"]);
    }

    #[test]
    fn build_attach_args_returns_correct_args() {
        let args = build_attach_args("my-session");
        assert_eq!(args, vec!["attach", "my-session"]);
    }

    #[test]
    fn build_delete_args_returns_correct_args() {
        let args = build_delete_args("my-session");
        assert_eq!(args, vec!["delete-session", "-f", "my-session"]);
    }

    #[test]
    fn parse_exited_sessions_returns_exited_session_names() {
        let output = "old-project [Created 2days ago] (EXITED - attach to resurrect)\n";
        let sessions = parse_exited_sessions(output);
        assert_eq!(sessions, vec!["old-project"]);
    }

    #[test]
    fn parse_exited_sessions_skips_running_sessions() {
        let output = "work [Created 1day ago] \n\
                      zism [Created 5m ago] (current)\n\
                      old-project [Created 2days ago] (EXITED - attach to resurrect)\n";
        let sessions = parse_exited_sessions(output);
        assert_eq!(sessions, vec!["old-project"]);
    }

    #[test]
    fn parse_exited_sessions_keeps_brackets_in_session_name() {
        let output = "a [b] [Created 2days ago] (EXITED - attach to resurrect)\n";
        let sessions = parse_exited_sessions(output);
        assert_eq!(sessions, vec!["a [b]"]);
    }

    #[test]
    fn parse_exited_sessions_ignores_marker_in_running_session_name() {
        let output = "x (EXITED - attach to resurrect) [Created 1day ago] \n";
        assert!(parse_exited_sessions(output).is_empty());
    }

    #[test]
    fn parse_exited_sessions_returns_empty_for_empty_input() {
        assert!(parse_exited_sessions("").is_empty());
    }

    #[test]
    fn build_prune_args_returns_correct_args() {
        assert_eq!(build_prune_args(), vec!["delete-all-sessions", "-y"]);
    }
}

mod action;
mod banner;
mod guake;
mod self_update;
mod ui;
mod zellij;

use anyhow::Result;
use clap::Parser;

use action::Action;

#[derive(Parser)]
#[command(version)]
struct Args {
    /// Number of candidates to display at once
    #[arg(long, default_value_t = 24)]
    page_size: usize,

    /// Rename Guake tab to session name on create/attach
    #[arg(long)]
    guake: bool,

    /// Print banner and exit
    #[arg(long, conflicts_with = "no_banner")]
    banner: bool,

    /// Suppress banner display
    #[arg(long, conflicts_with = "banner")]
    no_banner: bool,

    /// Update zism to the latest release
    #[arg(long)]
    self_update: bool,
}

fn is_inside_zellij() -> bool {
    std::env::var("ZELLIJ_SESSION_NAME").is_ok()
}

fn run(args: &Args) -> Result<()> {
    if args.self_update {
        return self_update::self_update();
    }

    if !args.no_banner {
        banner::print_banner();
    }

    if args.banner {
        return Ok(());
    }

    if is_inside_zellij() {
        eprintln!("Already inside a Zellij session. Please run zism from outside Zellij.");
        std::process::exit(1);
    }

    loop {
        let sessions = zellij::list_sessions()?;
        let has_sessions = !sessions.is_empty();

        ui::print_sessions("Active sessions:", &sessions);

        match ui::select_action(has_sessions)? {
            Action::Create => {
                let Some(name) = ui::input_session_name(Action::Create)? else {
                    continue;
                };
                if args.guake && guake::is_inside_guake() {
                    guake::rename_tab(&name)?;
                }
                zellij::create_session(&name)?;
                break;
            }
            Action::CreateWithDir => {
                let Some(cwd) = ui::input_directory(args.page_size, Action::CreateWithDir)? else {
                    continue;
                };
                let name = cwd
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if args.guake && guake::is_inside_guake() {
                    guake::rename_tab(&name)?;
                }
                zellij::create_session_with_dir(&name, &cwd)?;
                break;
            }
            Action::Attach => {
                let Some(session) = ui::select_session(&sessions, Action::Attach)? else {
                    continue;
                };
                if args.guake && guake::is_inside_guake() {
                    guake::rename_tab(&session)?;
                }
                zellij::attach_session(&session)?;
                break;
            }
            Action::Delete => loop {
                let sessions = zellij::list_sessions()?;
                if sessions.is_empty() {
                    break;
                }
                let Some(session) = ui::select_session(&sessions, Action::Delete)? else {
                    break;
                };
                zellij::delete_session(&session)?;
                println!("Deleted session '{session}'");
            },
            Action::Prune => {
                let sessions = zellij::list_exited_sessions()?;
                if sessions.is_empty() {
                    println!("No exited sessions to prune");
                    continue;
                }
                ui::print_sessions("Exited sessions:", &sessions);
                if !ui::confirm_prune(Action::Prune)? {
                    continue;
                }
                zellij::prune_sessions()?;
                for session in &sessions {
                    println!("Deleted session '{session}'");
                }
            }
            Action::Exit => {
                println!("See you next session!");
                break;
            }
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    run(&args)
}

#[cfg(test)]
mod tests {
    use serial_test::serial;

    use super::*;

    #[test]
    fn self_update_flag_is_parsed() {
        let args = Args::try_parse_from(["zism", "--self-update"]).unwrap();
        assert!(args.self_update);
    }

    #[test]
    #[serial]
    fn is_inside_zellij_returns_true_when_env_set() {
        unsafe { std::env::set_var("ZELLIJ_SESSION_NAME", "test") };
        assert!(is_inside_zellij());
        unsafe { std::env::remove_var("ZELLIJ_SESSION_NAME") };
    }

    #[test]
    #[serial]
    fn is_inside_zellij_returns_false_when_env_unset() {
        unsafe { std::env::remove_var("ZELLIJ_SESSION_NAME") };
        assert!(!is_inside_zellij());
    }
}

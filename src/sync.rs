use crate::{command::SyncCommand, config::Config};

use color_eyre::{Result, eyre::eyre, owo_colors::OwoColorize};

pub fn sync(SyncCommand { rebase, autostash }: SyncCommand) -> Result<()> {
    let mut config_path = std::env::current_exe()?;
    config_path.pop();
    config_path.push("gwt.toml");

    let config = std::fs::read_to_string(config_path)
        .ok()
        .and_then(|x| toml::from_str::<Config>(&x).ok())
        .unwrap_or_default();

    let rev_parse = std::process::Command::new("git")
        .arg("rev-parse")
        .arg("--show-toplevel")
        .output()?;

    if !rev_parse.status.success() {
        return Err(eyre!("git rev-parse failed"));
    }

    let fetch_command = std::process::Command::new("git")
        .arg("fetch")
        .arg(&config.remote)
        .status()?;

    if !fetch_command.success() {
        return Err(eyre!("git fetch failed"));
    }

    let mut merge_command = std::process::Command::new("git");

    if rebase {
        merge_command.arg("rebase");
    } else {
        merge_command.arg("merge");
    }

    if autostash {
        merge_command.arg("--autostash");
    }

    let output = merge_command
        .arg(format!("{}/{}", config.remote, config.default_branch))
        .status()?;

    if !output.success() {
        let merge_has_conflict = std::process::Command::new("git")
            .arg("diff")
            .arg("--name-only")
            .arg("--diff-filter=U")
            .output()?;

        let output = std::str::from_utf8(&merge_has_conflict.stdout)?;
        if output.trim().is_empty() {
            return Err(eyre!(
                "git {} failed",
                if rebase { "rebase" } else { "merge" }
            ));
        }

        eprintln!("{} git conflicts detected", "Warning:".yellow().bold());
        eprintln!("{output}");

        return Ok(());
    }

    Ok(())
}

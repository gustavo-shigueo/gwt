use crate::{command::RemoveCommand, config::Config};
use color_eyre::{Result, eyre::eyre};
use std::path::PathBuf;

pub fn remove(RemoveCommand { name, force }: RemoveCommand) -> Result<()> {
    if name.contains('\'') || name.contains("__") {
        return Err(eyre!(
            r#"gwt cannot handle branch names that include "'" or "__""#
        ));
    }

    let mut config_path = std::env::current_exe()?;
    config_path.pop();
    config_path.push("gwt.toml");

    let config = std::fs::read_to_string(config_path)
        .ok()
        .and_then(|x| toml::from_str::<Config>(&x).ok())
        .unwrap_or_default();

    if name == config.default_branch {
        return Err(eyre!("Cannot delete '{}' worktree", config.default_branch));
    }

    let rev_parse = std::process::Command::new("git")
        .arg("rev-parse")
        .arg("--show-toplevel")
        .output()?;

    if !rev_parse.status.success() {
        return Err(eyre!("git rev-parse failed"));
    }

    let mut directory = PathBuf::from(std::str::from_utf8(&rev_parse.stdout)?.trim_end());
    directory.pop();
    directory.push(name.replace('/', "__"));

    if std::env::current_dir()?
        .canonicalize()?
        .starts_with(directory.canonicalize()?)
    {
        return Err(eyre!(
            "To delete the currently active worktree, please run a bare `gwt remove`",
        ));
    }

    if !force {
        let status = std::process::Command::new("git")
            .arg("fetch")
            .arg(&config.remote)
            .status()?;

        if !status.success() {
            return Err(eyre!("git fetch failed"));
        }

        let upstream = std::process::Command::new("git")
            .arg("for-each-ref")
            .arg("--format=%(upstream)")
            .arg(format!("refs/heads/{name}"))
            .output()?;

        let upstream = std::str::from_utf8(&upstream.stdout)
            .unwrap_or_default()
            .trim();

        let target = if upstream.is_empty() {
            &format!("{}/{}", config.remote, config.default_branch)
        } else {
            upstream
        };

        let is_fully_merged = std::process::Command::new("git")
            .arg("merge-base")
            .arg("--is-ancestor")
            .arg(&name)
            .arg(target)
            .status()
            .is_ok_and(|status| status.success());

        if !is_fully_merged {
            return Err(eyre!(
                "The worktree '{name}' is not fully merged. If you are sure you want to delete this worktree, run 'gwt remove -f {name}'.",
            ));
        }
    }

    let mut command = std::process::Command::new("git");
    command.arg("worktree").arg("remove").arg(&directory);

    if force {
        command.arg("--force");
    }

    let output = command.output()?;

    if !output.status.success() {
        return Err(eyre!(
            "git worktree remove exited with {}:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let output = std::process::Command::new("git")
        .arg("branch")
        .arg(if force { "-D" } else { "-d" })
        .arg(&name)
        .output()?;

    if !output.status.success() {
        return Err(eyre!(
            "git branch {} exited with {}:\n{}",
            if force { "-D" } else { "-d" },
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(())
}

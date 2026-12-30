use anyhow::Result;
use std::env;
use std::fs;

mod add;
mod config;
mod edit;
mod get;
mod init;
mod list;
mod remove;

pub use add::add;
pub use add::add_call;
pub use config::config;
pub use edit::edit;
pub use get::get;
pub use init::init;
pub use list::list;
pub use remove::remove;
pub use remove::remove_call;

/// Resolves a user-supplied shortcut path, expanding `~` and `.` and normalizing `$HOME` to `~`.
pub(crate) fn resolve_shortcut_location(location: &str) -> Result<String> {
    let home = env::var("HOME")?;

    if location == "." {
        return Ok(env::current_dir()?.display().to_string());
    }

    if location.starts_with(&home) {
        return Ok(location.replacen(&home, "~", 1));
    }

    let expanded = if location == "~" {
        home.clone()
    } else if let Some(rest) = location.strip_prefix("~/") {
        format!("{}/{}", home, rest)
    } else {
        location.to_string()
    };

    let canonical = fs::canonicalize(expanded)?.display().to_string();
    if canonical.starts_with(&home) {
        return Ok(canonical.replacen(&home, "~", 1));
    }

    if let Ok(canonical_home) = fs::canonicalize(&home) {
        let canonical_home_str = canonical_home.display().to_string();
        if canonical.starts_with(&canonical_home_str) {
            return Ok(canonical.replacen(&canonical_home_str, "~", 1));
        }
    }

    Ok(canonical)
}

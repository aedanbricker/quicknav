use anyhow::{anyhow, Result};
use colored::*;
use std::io::{self, BufRead, Write};

use crate::config;
use crate::utils::prompt;

pub fn remove(shortcut: Option<String>, interactive: bool) -> Result<i32> {
    let mut config: config::Config = config::Config::load()?;
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut stdout = io::stdout();

    if interactive {
        prompt::clear_terminal_if_tty()?;
        if remove_interactive(&mut config, &mut reader, &mut stdout, shortcut)? {
            config.update()?;
        }
    } else {
        let shortcut = shortcut.ok_or_else(|| anyhow!("Missing shortcut name."))?;
        apply_remove(&mut config, &mut stdout, &shortcut)?;
        config.update()?;
    }

    Ok(0)
}

fn remove_interactive<R: BufRead, W: Write>(
    config: &mut config::Config,
    reader: &mut R,
    writer: &mut W,
    shortcut: Option<String>,
) -> Result<bool> {
    if config.shortcuts.is_empty() {
        return Err(anyhow!(
            "You haven't set up any shortcuts yet, get started with quicknav add."
        ));
    }

    let shortcut_name = match shortcut {
        Some(s) => s,
        None => {
            let available: Vec<&str> = config.shortcuts.iter().map(|s| s.name.as_str()).collect();
            writeln!(writer, "Available shortcuts: {}", available.join(", "))?;
            prompt::prompt_required(
                reader,
                writer,
                "Which shortcut would you like to remove (by name)?",
                "Shortcut",
            )?
        }
    };

    let matched_name = config
        .shortcuts
        .iter()
        .find(|s| s.name.to_lowercase() == shortcut_name.to_lowercase())
        .map(|s| s.name.clone())
        .ok_or_else(|| {
            anyhow!(format!(
                "Shortcut with call {} was not found.",
                shortcut_name
            ))
        })?;

    if !prompt::prompt_confirm(
        reader,
        writer,
        &format!(
            "Are you sure you want to remove shortcut '{}'?",
            matched_name
        ),
    )? {
        writeln!(writer, "Removal cancelled.")?;
        return Ok(false);
    }

    apply_remove(config, writer, &shortcut_name)?;
    Ok(true)
}

fn apply_remove<W: Write>(
    config: &mut config::Config,
    writer: &mut W,
    shortcut: &str,
) -> Result<()> {
    let mut found_shortcut = false;
    let mut index_to_remove: usize = 0;

    for (i, shortcut_conf) in config.shortcuts.iter().enumerate() {
        if shortcut_conf.name.to_lowercase() == shortcut.to_lowercase() {
            found_shortcut = true;
            index_to_remove = i;
        }
    }

    if !found_shortcut {
        return Err(anyhow!(format!(
            "Shortcut with call {} was not found.",
            shortcut,
        )));
    }

    config.shortcuts.remove(index_to_remove);
    writeln!(writer, "{} {}", "Shortcut removed:".green(), shortcut)?;

    Ok(())
}

pub fn remove_call(call: String) -> Result<i32> {
    let mut config: config::Config = config::Config::load()?;
    let mut found_shortcut = false;
    let mut shortcut_index: usize = 0;
    let mut call_index: usize = 0;

    for (i, shortcut_conf) in &mut config.shortcuts.iter().enumerate() {
        if shortcut_conf.calls.iter().any(|c| c == &call) {
            found_shortcut = true;
            shortcut_index = i;

            for (i, call_conf) in shortcut_conf.calls.iter().enumerate() {
                if call_conf == &call {
                    call_index = i
                }
            }
        }
    }

    if !found_shortcut {
        return Err(anyhow!(format!(
            "Shortcut with call {} was not found.",
            call,
        )));
    }

    if config.shortcuts[shortcut_index].calls.len() == 1 {
        return Err(anyhow!(format!(
            "Shortcuts must have one call. Please either add a new call before trying to remove one or remove the whole shortcut using {} {}",
            "quicknav remove".yellow(),
            config.shortcuts[shortcut_index].name.yellow(),
        )));
    }

    config.shortcuts[shortcut_index].calls.remove(call_index);
    config.update()?;
    println!("{} {}", "Call removed:".green(), &call);

    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sample_config() -> config::Config {
        config::Config {
            shortcuts: vec![config::Shortcut {
                name: "proj".to_string(),
                description: "desc".to_string(),
                location: "/tmp".to_string(),
                calls: vec!["proj".to_string()],
            }],
            options: config::Options::default(),
        }
    }

    #[test]
    fn remove_interactive_removes_when_confirmed() {
        let mut cfg = sample_config();
        let mut input = Cursor::new(b"proj\ny\n");
        let mut output = Vec::new();

        let removed = remove_interactive(&mut cfg, &mut input, &mut output, None).unwrap();
        assert!(removed);
        assert!(cfg.shortcuts.is_empty());
    }

    #[test]
    fn remove_interactive_cancels_when_declined() {
        let mut cfg = sample_config();
        let mut input = Cursor::new(b"proj\nn\n");
        let mut output = Vec::new();

        let removed = remove_interactive(&mut cfg, &mut input, &mut output, None).unwrap();
        assert!(!removed);
        assert_eq!(cfg.shortcuts.len(), 1);
    }

    #[test]
    fn remove_interactive_errors_when_no_shortcuts_exist() {
        let mut cfg = config::Config {
            shortcuts: vec![],
            options: config::Options::default(),
        };
        let mut input = Cursor::new(b"");
        let mut output = Vec::new();

        let err = remove_interactive(&mut cfg, &mut input, &mut output, None).unwrap_err();
        assert!(err.to_string().contains("haven't set up any shortcuts"));
    }
}

use anyhow::{anyhow, Result};
use colored::*;
use std::io::{self, BufRead, Write};

use crate::config;
use crate::utils::prompt;

pub fn edit(
    shortcut: Option<String>,
    location: Option<String>,
    name: Option<String>,
    description: Option<String>,
    interactive: bool,
) -> Result<i32> {
    let mut config = config::Config::load()?;
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut stdout = io::stdout();

    if interactive {
        prompt::clear_terminal_if_tty()?;
        edit_interactive(
            &mut config,
            &mut reader,
            &mut stdout,
            shortcut,
            location,
            name,
            description,
        )?;
    } else {
        let shortcut = shortcut.ok_or_else(|| anyhow!("Missing shortcut name."))?;
        apply_edit(
            &mut config,
            &mut stdout,
            &shortcut,
            location,
            name,
            description,
        )?;
    }

    config.update()?;
    Ok(0)
}

fn edit_interactive<R: BufRead, W: Write>(
    config: &mut config::Config,
    reader: &mut R,
    writer: &mut W,
    shortcut: Option<String>,
    location: Option<String>,
    name: Option<String>,
    description: Option<String>,
) -> Result<()> {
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
                "Which shortcut would you like to edit (by name)?",
                "Shortcut",
            )?
        }
    };

    let (current_location, current_name, current_description) = {
        let existing = config
            .shortcuts
            .iter()
            .find(|s| s.name.to_lowercase() == shortcut_name.to_lowercase())
            .ok_or_else(|| {
                anyhow!(format!(
                    "Shortcut with name {} was not found.",
                    shortcut_name
                ))
            })?;
        (
            existing.location.clone(),
            existing.name.clone(),
            existing.description.clone(),
        )
    };

    let location = match location {
        Some(loc) => Some(loc),
        None => prompt::prompt_optional(
            reader,
            writer,
            &format!(
                "New location (current: '{}', press Enter to keep):",
                current_location
            ),
        )?,
    };

    let name = match name {
        Some(n) => Some(n),
        None => prompt::prompt_optional(
            reader,
            writer,
            &format!(
                "New name (current: '{}', press Enter to keep):",
                current_name
            ),
        )?,
    };

    let description = match description {
        Some(d) => Some(d),
        None => prompt::prompt_optional(
            reader,
            writer,
            &format!(
                "New description (current: '{}', press Enter to keep):",
                current_description
            ),
        )?,
    };

    apply_edit(config, writer, &shortcut_name, location, name, description)
}

fn apply_edit<W: Write>(
    config: &mut config::Config,
    writer: &mut W,
    shortcut: &str,
    location: Option<String>,
    name: Option<String>,
    description: Option<String>,
) -> Result<()> {
    let mut res = "Shortcut edited: ".green().to_string();
    let mut valid_shortcut = false;

    for shortcut_conf in &mut config.shortcuts {
        if shortcut_conf.name.to_lowercase() == shortcut.to_lowercase() {
            valid_shortcut = true;

            if let (None, None, None) = (&location, &name, &description) {
                return Err(anyhow!("No data was provided to edit {}.", shortcut));
            }

            match &name {
                Some(n) => {
                    shortcut_conf.name = n.to_owned();
                    res.push_str(n);
                }
                _ => res.push_str(&shortcut_conf.name),
            }

            if let Some(location) = &location {
                shortcut_conf.location = super::resolve_shortcut_location(location)?;
                res.push_str(&format!("\nLocation: {}", shortcut_conf.location));
            }

            if let Some(description) = &description {
                shortcut_conf.description = description.to_owned();
                res.push_str(&format!("\nDescription: {}", description));
            }
        }
    }

    if !valid_shortcut {
        return Err(anyhow!(format!(
            "Shortcut with name {} was not found.",
            shortcut,
        )));
    }

    writeln!(writer, "{}", res)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sample_config() -> config::Config {
        config::Config {
            shortcuts: vec![config::Shortcut {
                name: "proj".to_string(),
                description: "old desc".to_string(),
                location: "/tmp".to_string(),
                calls: vec!["proj".to_string()],
            }],
            options: config::Options::default(),
        }
    }

    #[test]
    fn edit_interactive_updates_provided_fields_and_keeps_blank() {
        let mut cfg = sample_config();
        let mut input = Cursor::new(b"proj\n\nprojects\nupdated desc\n");
        let mut output = Vec::new();

        edit_interactive(&mut cfg, &mut input, &mut output, None, None, None, None).unwrap();

        assert_eq!(cfg.shortcuts[0].location, "/tmp");
        assert_eq!(cfg.shortcuts[0].name, "projects");
        assert_eq!(cfg.shortcuts[0].description, "updated desc");
    }

    #[test]
    fn edit_interactive_errors_when_no_shortcuts_exist() {
        let mut cfg = config::Config {
            shortcuts: vec![],
            options: config::Options::default(),
        };
        let mut input = Cursor::new(b"");
        let mut output = Vec::new();

        let err = edit_interactive(&mut cfg, &mut input, &mut output, None, None, None, None)
            .unwrap_err();
        assert!(err.to_string().contains("haven't set up any shortcuts"));
    }

    #[test]
    fn edit_interactive_errors_when_no_changes_entered() {
        let mut cfg = sample_config();
        let mut input = Cursor::new(b"proj\n\n\n\n");
        let mut output = Vec::new();

        let err = edit_interactive(&mut cfg, &mut input, &mut output, None, None, None, None)
            .unwrap_err();
        assert!(err.to_string().contains("No data was provided to edit"));
    }
}

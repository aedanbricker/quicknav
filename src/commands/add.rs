use anyhow::{anyhow, Result};
use colored::*;
use std::io::{self, BufRead, Write};

use crate::config;
use crate::utils::prompt;

pub fn add(
    call: Option<String>,
    location: Option<String>,
    name: Option<String>,
    description: Option<String>,
    interactive: bool,
) -> Result<i32> {
    let mut config: config::Config = config::Config::load()?;
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut stdout = io::stdout();

    let (call, location, name, description) = if interactive {
        prompt::clear_terminal_if_tty()?;
        collect_add_inputs(
            &config,
            &mut reader,
            &mut stdout,
            call,
            location,
            name,
            description,
        )?
    } else {
        (
            call.ok_or_else(|| anyhow!("Missing shortcut call."))?,
            location.ok_or_else(|| anyhow!("Missing shortcut location."))?,
            name,
            description,
        )
    };

    apply_add(&mut config, &mut stdout, call, location, name, description)?;
    config.update()?;

    Ok(0)
}

fn ensure_call_available(config: &config::Config, call: &str) -> Result<()> {
    for shortcut_conf in &config.shortcuts {
        if shortcut_conf.calls.iter().any(|c| c == call) {
            return Err(anyhow!(format!(
                "Shortcut with call {} already exists. Consider using {}.",
                call,
                format!("quicknav edit {}", call).yellow()
            )));
        }
    }
    Ok(())
}

fn collect_add_inputs<R: BufRead, W: Write>(
    config: &config::Config,
    reader: &mut R,
    writer: &mut W,
    call: Option<String>,
    location: Option<String>,
    name: Option<String>,
    description: Option<String>,
) -> Result<(String, String, Option<String>, Option<String>)> {
    let call = match call {
        Some(c) => c,
        None => prompt::prompt_required(
            reader,
            writer,
            "What is the call for the new shortcut?",
            "Call",
        )?,
    };
    ensure_call_available(config, &call)?;

    let location = match location {
        Some(loc) => loc,
        None => prompt::prompt_required(
            reader,
            writer,
            "What is the path to the shortcut directory?",
            "Location",
        )?,
    };

    let name = match name {
        Some(n) => Some(n),
        None => prompt::prompt_optional(
            reader,
            writer,
            &format!(
                "What is the name of the new shortcut? (leave blank for '{}'):",
                call
            ),
        )?,
    };

    let description = match description {
        Some(d) => Some(d),
        None => prompt::prompt_optional(
            reader,
            writer,
            &format!(
                "What is the description of the new shortcut? (leave blank for '{}'):",
                call
            ),
        )?,
    };

    Ok((call, location, name, description))
}

fn apply_add<W: Write>(
    config: &mut config::Config,
    writer: &mut W,
    call: String,
    location: String,
    name: Option<String>,
    description: Option<String>,
) -> Result<()> {
    ensure_call_available(config, &call)?;

    let shortcut_name = name.unwrap_or_else(|| call.clone());
    let shortcut_description = description.unwrap_or_else(|| call.clone());
    let shortcut_location = super::resolve_shortcut_location(&location)?;

    let new_shortcut = config::Shortcut {
        name: shortcut_name,
        description: shortcut_description,
        location: shortcut_location,
        calls: vec![call.clone()],
    };

    config.shortcuts.push(new_shortcut);
    writeln!(writer, "{} {}", "New shortcut added:".green(), call)?;

    Ok(())
}

pub fn add_call(shortcut: String, call: String) -> Result<i32> {
    let mut config: config::Config = config::Config::load()?;
    let mut found_shortcut = false;
    let mut shortcut_index: usize = 0;

    for (i, shortcut_conf) in &mut config.shortcuts.iter().enumerate() {
        if shortcut_conf.name.to_lowercase() == shortcut.to_lowercase() {
            found_shortcut = true;
            shortcut_index = i;
        }
    }

    if !found_shortcut {
        return Err(anyhow!(format!(
            "Shortcut with name {} was not found.",
            shortcut,
        )));
    }

    for shortcut_conf in &mut config.shortcuts {
        if shortcut_conf.calls.iter().any(|c| c == &call) {
            return Err(anyhow!(format!(
                "Call {} already exists on the shortcut named {}.",
                &call, shortcut_conf.name
            )));
        }
    }

    config.shortcuts[shortcut_index].calls.push(call.to_owned());
    config.update()?;
    println!("{} {}", "New call added:".green(), &call);

    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn empty_config() -> config::Config {
        config::Config {
            shortcuts: vec![],
            options: config::Options::default(),
        }
    }

    #[test]
    fn collect_add_inputs_prompts_all_fields() {
        let cfg = empty_config();
        let mut input = Cursor::new(b"proj\n/tmp\nProjects\nAll my projects\n");
        let mut output = Vec::new();

        let (call, loc, name, desc) =
            collect_add_inputs(&cfg, &mut input, &mut output, None, None, None, None).unwrap();

        assert_eq!(call, "proj");
        assert_eq!(loc, "/tmp");
        assert_eq!(name.as_deref(), Some("Projects"));
        assert_eq!(desc.as_deref(), Some("All my projects"));
    }

    #[test]
    fn collect_add_inputs_rejects_duplicate_call_early() {
        let mut cfg = empty_config();
        cfg.shortcuts.push(config::Shortcut {
            name: "proj".to_string(),
            description: "proj".to_string(),
            location: "/tmp".to_string(),
            calls: vec!["proj".to_string()],
        });

        let mut input = Cursor::new(b"proj\n");
        let mut output = Vec::new();
        let err =
            collect_add_inputs(&cfg, &mut input, &mut output, None, None, None, None).unwrap_err();
        assert!(err.to_string().contains("already exists"));
    }

    #[test]
    fn apply_add_defaults_name_and_description_to_call() {
        let mut cfg = empty_config();
        let mut output = Vec::new();
        apply_add(
            &mut cfg,
            &mut output,
            "tmp".to_string(),
            ".".to_string(),
            None,
            None,
        )
        .unwrap();

        assert_eq!(cfg.shortcuts.len(), 1);
        assert_eq!(cfg.shortcuts[0].name, "tmp");
        assert_eq!(cfg.shortcuts[0].description, "tmp");
        assert_eq!(cfg.shortcuts[0].calls, vec!["tmp"]);
    }
}

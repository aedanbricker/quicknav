use anyhow::{anyhow, Result};
use std::io::{self, BufRead, IsTerminal, Write};

/// Clears the terminal screen when stdout is an interactive TTY.
pub fn clear_terminal_if_tty() -> io::Result<()> {
    if io::stdout().is_terminal() {
        let mut stdout = io::stdout();
        stdout.write_all(b"\x1B[2J\x1B[1;1H")?;
        stdout.flush()?;
    }
    Ok(())
}

/// Writes a prompt and reads a trimmed line from `reader`.
pub fn prompt_line<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    message: &str,
) -> Result<String> {
    write!(writer, "{} ", message)?;
    writer.flush()?;

    let mut input = String::new();
    let bytes_read = reader.read_line(&mut input)?;
    if bytes_read == 0 {
        return Err(anyhow!("Interactive input cancelled."));
    }

    Ok(input.trim().to_string())
}

/// Prompts until a non-empty trimmed value is entered or EOF is reached.
pub fn prompt_required<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    message: &str,
    field_name: &str,
) -> Result<String> {
    loop {
        let value = prompt_line(reader, writer, message)?;
        if !value.is_empty() {
            return Ok(value);
        }
        writeln!(writer, "{} cannot be empty. Please try again.", field_name)?;
    }
}

/// Prompts for an optional trimmed value, returning `None` on empty input.
pub fn prompt_optional<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    message: &str,
) -> Result<Option<String>> {
    let value = prompt_line(reader, writer, message)?;
    if value.is_empty() {
        Ok(None)
    } else {
        Ok(Some(value))
    }
}

/// Prompts for a yes/no confirmation defaulting to false (`[y/N]`).
pub fn prompt_confirm<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    message: &str,
) -> Result<bool> {
    loop {
        let prompt = format!("{} [y/N]:", message);
        let value = prompt_line(reader, writer, &prompt)?;
        match value.to_lowercase().as_str() {
            "" | "n" | "no" => return Ok(false),
            "y" | "yes" => return Ok(true),
            _ => writeln!(writer, "Please enter 'y' or 'n'.")?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn prompt_required_reprompts_on_empty_line() {
        let mut input = Cursor::new(b"\n  \nmy_call\n");
        let mut output = Vec::new();
        let res = prompt_required(&mut input, &mut output, "Call:", "Call").unwrap();
        assert_eq!(res, "my_call");
        let printed = String::from_utf8(output).unwrap();
        assert!(printed.contains("Call cannot be empty. Please try again."));
    }

    #[test]
    fn prompt_required_errors_on_eof() {
        let mut input = Cursor::new(b"");
        let mut output = Vec::new();
        let err = prompt_required(&mut input, &mut output, "Call:", "Call").unwrap_err();
        assert!(err.to_string().contains("Interactive input cancelled"));
    }

    #[test]
    fn prompt_optional_returns_none_on_blank_and_some_on_value() {
        let mut input = Cursor::new(b"\nhello world\n");
        let mut output = Vec::new();
        assert_eq!(
            prompt_optional(&mut input, &mut output, "Name:").unwrap(),
            None
        );
        assert_eq!(
            prompt_optional(&mut input, &mut output, "Desc:").unwrap(),
            Some("hello world".to_string())
        );
    }

    #[test]
    fn prompt_confirm_handles_yes_no_default_and_invalid() {
        let mut input = Cursor::new(b"maybe\nyes\n\nN\n");
        let mut output = Vec::new();
        assert!(prompt_confirm(&mut input, &mut output, "Confirm?").unwrap());
        assert!(!prompt_confirm(&mut input, &mut output, "Confirm?").unwrap());
        assert!(!prompt_confirm(&mut input, &mut output, "Confirm?").unwrap());
        let printed = String::from_utf8(output).unwrap();
        assert!(printed.contains("Please enter 'y' or 'n'."));
    }
}

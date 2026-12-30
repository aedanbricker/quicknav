use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestEnv {
    root: PathBuf,
    home: PathBuf,
    xdg_config: PathBuf,
}

impl TestEnv {
    fn new() -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("quicknav_test_{}_{}", std::process::id(), id));
        let home = root.join("home");
        let xdg_config = root.join("config");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&xdg_config).unwrap();
        Self {
            root,
            home,
            xdg_config,
        }
    }

    fn config_file(&self) -> PathBuf {
        self.xdg_config.join("quicknav").join("quicknav.json")
    }

    fn read_config(&self) -> String {
        fs::read_to_string(self.config_file()).unwrap()
    }

    fn run(&self, args: &[&str], stdin_data: Option<&str>) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_quicknav"));
        cmd.args(args)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.xdg_config)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if stdin_data.is_some() {
            cmd.stdin(Stdio::piped());
        } else {
            cmd.stdin(Stdio::null());
        }

        let mut child = cmd.spawn().unwrap();
        if let Some(input) = stdin_data {
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
        }
        child.wait_with_output().unwrap()
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn create_dir(path: &Path) {
    fs::create_dir_all(path).unwrap();
}

#[test]
fn add_interactive_creates_shortcut_with_defaults() {
    let env = TestEnv::new();
    let target = env.root.join("projects");
    create_dir(&target);

    let stdin = format!("proj\n{}\n\n\n", target.display());
    let output = env.run(&["add", "-i"], Some(&stdin));

    assert!(
        output.status.success(),
        "stderr: {}, stdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("What is the call for the new shortcut?"));
    assert!(stdout.contains("What is the path to the shortcut directory?"));
    assert!(stdout.contains("New shortcut added:"));

    let config = env.read_config();
    assert!(config.contains("\"name\": \"proj\""));
    assert!(config.contains("\"description\": \"proj\""));
    assert!(config.contains("\"proj\""));
}

#[test]
fn add_interactive_expands_tilde_and_uses_custom_metadata() {
    let env = TestEnv::new();
    let target = env.home.join("work");
    create_dir(&target);

    let output = env.run(
        &["add", "--interactive"],
        Some("wk\n~/work\nWork Dir\nMy work folder\n"),
    );
    assert!(output.status.success());

    let config = env.read_config();
    assert!(config.contains("\"name\": \"Work Dir\""));
    assert!(config.contains("\"description\": \"My work folder\""));
    assert!(config.contains("\"location\": \"~/work\""));

    let get_out = env.run(&["get", "wk"], None);
    assert!(get_out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&get_out.stdout).trim(),
        target.display().to_string()
    );
}

#[test]
fn add_requires_positional_args_without_interactive() {
    let env = TestEnv::new();
    let output = env.run(&["add"], None);
    assert!(!output.status.success());

    let partial = env.run(&["add", "proj"], None);
    assert!(!partial.status.success());
}

#[test]
fn edit_interactive_updates_selected_fields_and_preserves_blank_fields() {
    let env = TestEnv::new();
    let dir_a = env.home.join("alpha");
    let dir_b = env.home.join("beta");
    create_dir(&dir_a);
    create_dir(&dir_b);

    let add_out = env.run(
        &[
            "add",
            "al",
            &dir_a.display().to_string(),
            "-n",
            "alpha",
            "-d",
            "first",
        ],
        None,
    );
    assert!(add_out.status.success());

    let edit_out = env.run(
        &["edit", "-i"],
        Some("alpha\n~/beta\n\nupdated description\n"),
    );
    assert!(
        edit_out.status.success(),
        "stdout: {}",
        String::from_utf8_lossy(&edit_out.stdout)
    );

    let config = env.read_config();
    assert!(config.contains("\"name\": \"alpha\""));
    assert!(config.contains("\"location\": \"~/beta\""));
    assert!(config.contains("\"description\": \"updated description\""));
}

#[test]
fn edit_interactive_errors_when_no_shortcuts_exist() {
    let env = TestEnv::new();
    let output = env.run(&["edit", "-i"], Some("proj\n"));
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("haven't set up any shortcuts"));
}

#[test]
fn remove_interactive_deletes_on_confirm_and_cancels_on_decline() {
    let env = TestEnv::new();
    let dir_a = env.home.join("alpha");
    create_dir(&dir_a);

    assert!(env
        .run(&["add", "al", &dir_a.display().to_string()], None)
        .status
        .success());

    // Decline removal first
    let cancel_out = env.run(&["remove", "-i"], Some("al\nn\n"));
    assert!(cancel_out.status.success());
    assert!(String::from_utf8_lossy(&cancel_out.stdout).contains("Removal cancelled."));
    assert!(env.read_config().contains("\"name\": \"al\""));

    // EOF should not delete either
    let eof_out = env.run(&["remove", "--interactive"], Some("al\n"));
    assert!(!eof_out.status.success());
    assert!(env.read_config().contains("\"name\": \"al\""));

    // Confirm removal
    let confirm_out = env.run(&["remove", "--interactive"], Some("al\ny\n"));
    assert!(confirm_out.status.success());
    assert!(String::from_utf8_lossy(&confirm_out.stdout).contains("Shortcut removed:"));
    assert!(!env.read_config().contains("\"name\": \"al\""));
}

#[test]
fn non_interactive_add_edit_remove_continue_to_work() {
    let env = TestEnv::new();
    let dir_a = env.home.join("one");
    let dir_b = env.home.join("two");
    create_dir(&dir_a);
    create_dir(&dir_b);

    assert!(env
        .run(
            &["add", "one", &dir_a.display().to_string(), "-n", "One"],
            None
        )
        .status
        .success());
    assert!(env
        .run(
            &["edit", "One", &dir_b.display().to_string(), "-d", "Two"],
            None
        )
        .status
        .success());
    assert!(env.read_config().contains("\"location\": \"~/two\""));

    assert!(env.run(&["remove", "One"], None).status.success());
    assert!(!env.read_config().contains("\"name\": \"One\""));
}

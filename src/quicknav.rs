use structopt::StructOpt;

#[derive(StructOpt)]
pub enum Quicknav {
    /// Gets the location of a provided shortcut
    Get {
        /// The location to find, known as a call in the
        /// config file
        location: String,
        /// If it should search for possible shortcuts
        #[structopt(short = "s", long = "search")]
        search: bool,
    },
    /// Lists the registered shortcuts
    #[structopt(alias = "ls")]
    List {
        /// The shortcut to search for (by name)
        shortcut: Option<String>,
        /// Display only the shortcut path
        #[structopt(short = "q", long = "quiet")]
        quiet: bool,
    },
    /// Adds a new shortcut
    #[structopt(alias = "new")]
    Add {
        /// The shortcut itself (call)
        #[structopt(required_unless = "interactive")]
        call: Option<String>,
        /// The shortcut location
        #[structopt(required_unless = "interactive")]
        location: Option<String>,
        /// The shortcut name
        #[structopt(short = "n", long = "name")]
        name: Option<String>,
        /// The shortcut description
        #[structopt(short = "d", long = "description")]
        description: Option<String>,
        /// Prompt for shortcut details interactively
        #[structopt(short = "i", long = "interactive")]
        interactive: bool,
    },
    /// Adds a new call for an existing
    /// shortcut
    #[structopt(alias = "new-call")]
    AddCall {
        /// The shortcut you are trying to
        /// add a call to (by name)
        shortcut: String,
        /// The call you want to be added
        call: String,
    },
    /// Edits an existing shortcut
    Edit {
        /// The shortcut to edit (by name)
        #[structopt(required_unless = "interactive")]
        shortcut: Option<String>,
        /// The new shortcut location
        location: Option<String>,
        /// The new shortcut name
        #[structopt(short = "n", long = "name")]
        name: Option<String>,
        /// The new shortcut description
        #[structopt(short = "d", long = "description")]
        description: Option<String>,
        /// Prompt for shortcut edits interactively
        #[structopt(short = "i", long = "interactive")]
        interactive: bool,
    },
    /// Removes a shortcut
    #[structopt(aliases = &["rm", "del", "delete"])]
    Remove {
        /// The shortcut to remove (by name)
        #[structopt(required_unless = "interactive")]
        shortcut: Option<String>,
        /// Prompt for shortcut removal interactively
        #[structopt(short = "i", long = "interactive")]
        interactive: bool,
    },
    /// Removes a call for an existing
    /// shortcut without removing the shortcut
    #[structopt(aliases = &["rm-call", "del-call", "delete-call"])]
    RemoveCall {
        /// The call you are trying to remove
        call: String,
    },
    /// Allows for command line configuration of
    /// options
    #[structopt(aliases = &["conf", "cfg", "cf"])]
    Config {
        /// The option to change
        option: Option<String>,
        /// The value to change the option to
        new_value: Option<String>,
    },
    /// Initalizes the shell profile
    Init {
        /// The shell profile to use
        shell: String,
        /// Optional way to change the invoke command
        #[structopt(short = "c", long = "command")]
        command: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_requires_args_unless_interactive() {
        assert!(Quicknav::from_iter_safe(&["quicknav", "add"]).is_err());
        assert!(Quicknav::from_iter_safe(&["quicknav", "add", "proj"]).is_err());
        assert!(Quicknav::from_iter_safe(&["quicknav", "add", "-i"]).is_ok());
        assert!(Quicknav::from_iter_safe(&["quicknav", "add", "--interactive"]).is_ok());
    }

    #[test]
    fn edit_requires_shortcut_unless_interactive() {
        assert!(Quicknav::from_iter_safe(&["quicknav", "edit"]).is_err());
        assert!(Quicknav::from_iter_safe(&["quicknav", "edit", "-i"]).is_ok());
        assert!(Quicknav::from_iter_safe(&["quicknav", "edit", "--interactive"]).is_ok());
    }

    #[test]
    fn remove_requires_shortcut_unless_interactive() {
        assert!(Quicknav::from_iter_safe(&["quicknav", "remove"]).is_err());
        assert!(Quicknav::from_iter_safe(&["quicknav", "remove", "-i"]).is_ok());
        assert!(Quicknav::from_iter_safe(&["quicknav", "remove", "--interactive"]).is_ok());
    }
}

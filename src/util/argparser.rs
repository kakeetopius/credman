use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, ValueHint};

#[derive(Parser, Debug)]
#[command
(version, about, long_about = None, author = "Kakeeto Pius",
after_long_help = "Note: cman checks the credential database in order of preference from the following places.\n
1. Command line argument --db-file\n
2. Environment variable $CMAN_DBFILE\n
3. Default location $HOME/.creds.db"
)]
pub struct CmanArgs {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, global = true, value_hint = ValueHint::FilePath)]
    /// Path to the database file.
    pub db_file: Option<String>,

    #[arg(long, global = true, value_hint = ValueHint::FilePath)]
    /// Path to a file containing the decryption password on its first line.
    pub passwd_file: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new database.
    Init(InitArgs),

    /// Manage login credentials.
    Login {
        #[command(subcommand)]
        command: LoginCommands,
    },

    /// Manage keys.
    Key {
        #[command(subcommand)]
        command: KeyCommands,
    },

    /// Add a secret to storage.
    #[command(
        after_long_help = "Rules for batch file:\n1. Each line has comma separated details of a single secret with the type as the first field\n\
        2. For type 'login' the format is login,secretname,username,password\n3. For type 'key' the format is key,secretname,username,description,key\n\
        4. If it is required that a given login credential's password is automatically generated, use ? as a placeholder ie login,secretname,username,?"
    )]

    /// Import secrets
    Import(ImportArgs),

    /// Export all secrets.
    Export(ExportArgs),

    /// Pull the credential database from a remote URL.
    Pull(PullArgs),

    /// Print all secrets.
    Ls,

    /// Carry out administrative tasks on the database.
    Admin {
        #[command(subcommand)]
        commands: AdminCommands,
    },

    /// Generate shell completions.
    Completions {
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Args, Debug)]
pub struct InitArgs {
    /// The path to initialse the database.
    #[arg(
        short,
        long,
        long_help = "The path to initialise the database. If not given $CMAN_DBFILE is used if that variable is not set, $HOME/.creds.db is used."
    )]
    pub path: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum LoginCommands {
    /// Add a login credential.
    Add(AddLoginArgs),

    /// Retrieve login credentials.
    Get(GetLoginArgs),

    /// Change a login credential.
    Change(ChangeLoginArgs),

    /// Delete login credentials.
    Delete(DeleteEntriesArgs),

    /// List login credentials.
    Ls,

    /// Export login credentials.
    Export(ExportArgs),
}

#[derive(Args, Debug)]
pub struct AddLoginArgs {
    /// Unique name of the login credential.
    pub name: Option<String>,

    /// Username or account identifier.
    #[arg(short, long)]
    pub user: Option<String>,

    /// Password to store. If omitted, cman generates one unless --no-auto is supplied.
    #[arg(long)]
    pub password: Option<String>,

    /// Length of the generated password.
    #[arg(short = 'l', long)]
    pub len: Option<usize>,

    /// Prompt for a password instead of generating one.
    #[arg(long = "no-auto")]
    pub no_auto: bool,
}

#[derive(Args, Debug)]
pub struct GetLoginArgs {
    /// Names of login credentials to retrieve.
    pub names: Option<Vec<String>>,

    /// Field to retrieve.
    #[arg(short, long, value_enum)]
    pub field: Option<LoginField>,

    #[command(flatten)]
    pub common: CommonGetArgs,
}

#[derive(Args, Debug)]
pub struct ChangeLoginArgs {
    /// Name of the login credential to change.
    pub name: Option<String>,

    /// Field to change.
    #[arg(short, long, value_enum)]
    pub field: Option<LoginField>,

    /// New value for the selected field.
    #[arg(short, long)]
    pub value: Option<String>,

    /// Generate a new password of this length.
    #[arg(short = 'l', long)]
    pub len: Option<usize>,

    /// Prompt for a new password instead of generating one.
    #[arg(long = "no-auto")]
    pub no_auto: bool,
}

#[derive(Subcommand, Debug)]
pub enum KeyCommands {
    /// Add an API key or other key.
    Add(AddKeyArgs),

    /// Retrieve keys.
    Get(GetKeyArgs),

    /// Change a key.
    Change(ChangeKeyArgs),

    /// Delete keys.
    Delete(DeleteEntriesArgs),

    /// List keys.
    Ls,

    /// Export all keys
    Export(ExportArgs),
}

#[derive(Args, Debug)]
pub struct AddKeyArgs {
    /// Unique name of the key.
    pub name: Option<String>,

    /// Username or account identifier.
    #[arg(short, long)]
    pub user: Option<String>,

    /// Description of the key.
    #[arg(short, long)]
    pub description: Option<String>,

    /// Key value to store. If omitted, cman prompts for it.
    #[arg(short, long)]
    pub key: Option<String>,
}

#[derive(Args, Debug)]
pub struct GetKeyArgs {
    /// Names of keys to retrieve.
    pub names: Option<Vec<String>>,

    /// Field to retrieve.
    #[arg(short, long, value_enum)]
    pub field: Option<KeyField>,

    #[command(flatten)]
    pub common: CommonGetArgs,
}

#[derive(Args, Debug)]
pub struct ChangeKeyArgs {
    /// Name of the key to change.
    pub name: Option<String>,

    /// Field to change.
    #[arg(short, long, value_enum)]
    pub field: Option<KeyField>,

    /// New value for the selected field.
    #[arg(short, long)]
    pub value: Option<String>,
}

#[derive(Args, Debug)]
pub struct PullArgs {
    /// The remote database url.
    #[arg(short = 'u', long = "url")]
    pub url: Option<String>,

    /// The file to write the remote database to. Defaults to CMAN_DBFILE environment variable or
    /// the $HOME/.creds.db file if the environment variable is missing.
    #[arg(short, long, value_name = "PATH")]
    pub out: Option<String>,
}

#[derive(Args, Debug)]
pub struct ExportArgs {
    /// Format to export the secret as.
    #[arg(value_enum, short, long, default_value = "list")]
    pub format: ExportFormats,

    /// Export JSON with human-readable formatting when using the JSON format.
    #[arg(short, long)]
    pub pretty: bool,

    /// File to write the exported secrets to. If omitted, output is printed to stdout.
    #[arg(short, long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub output_file: Option<String>,
}

#[derive(Args, Debug)]
pub struct ImportArgs {
    /// File to import credentials from.
    #[arg(short, long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub file: String,

    /// The length of passwords to generate for entries with the password placeholder '?'
    #[arg(short = 'l', long)]
    pub passlen: Option<usize>,
}

#[derive(Subcommand, Debug)]
pub enum AdminCommands {
    /// Change the master password
    ChangeMaster,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, ValueEnum)]
pub enum ExportFormats {
    /// A single set of login details or key details per line. The same format that cman add uses.
    List,
    /// JSON array of login credentials and keys.
    Json,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum LoginField {
    /// Username or account identifier.
    User,

    /// Unique entry name.
    Name,

    /// Login password.
    Pass,
}

impl std::fmt::Display for LoginField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::User => "user",
            Self::Name => "name",
            Self::Pass => "pass",
        };

        write!(f, "{value}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum KeyField {
    /// Unique entry name.
    Name,

    /// Key description.
    Desc,

    /// Username or account identifier.
    User,

    /// Key value.
    Key,
}

impl std::fmt::Display for KeyField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Name => "name",
            Self::Desc => "desc",
            Self::User => "user",
            Self::Key => "key",
        };

        write!(f, "{value}")
    }
}
#[derive(Args, Debug)]
pub struct CommonGetArgs {
    /// Print only the requested value.
    #[arg(short, long)]
    pub quiet: bool,

    /// Get one or more secrets interactively.
    #[arg(short, long)]
    pub multiple: bool,

    /// Print JSON output.
    #[arg(short, long)]
    pub json: bool,

    /// Pretty-print JSON output.
    #[arg(short, long)]
    pub pretty: bool,

    /// Do not copy the selected value to the clipboard.
    #[arg(long = "no-clipboard")]
    pub no_clipboard: bool,
}

#[derive(Args, Debug)]
pub struct DeleteEntriesArgs {
    /// Names of entries to delete.
    pub names: Option<Vec<String>>,

    /// Delete multiple entries.
    #[arg(short, long)]
    pub multiple: bool,
}

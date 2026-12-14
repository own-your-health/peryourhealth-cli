//! The command tree (piekstra-cli/1).

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use pk_cli_auth::LoginArgs;
use pk_cli_browser::BrowserArgs;
use pk_cli_config::profile::command::ProfilesWithoutAdopt;
use pk_cli_config::profile::{FlagHelp, ProfileFlag};
use pk_cli_core::CommonArgs;
use pk_cli_selfupdate::SelfUpdateArgs;

pub const BIN: &str = "peryourhealth";

/// What `--profile`'s help says.
pub struct Help;

impl FlagHelp for Help {
    const ABOUT: &'static str = "The login to use, one per One Healthcare ID. Every command that uses a \
                                 sign-in (auth, api) \
                                 requires it, except `auth reset`, which covers every profile; `auth reset` and the \
                                 other commands refuse it. There is no default.";
    const SIGN_IN: &'static str = "auth login --browser --profile <NAME>";
}

/// A patient's medical bills from PerYourHealth, the billing site Optum runs
/// for many physician groups and hospitals: each account's balances, the
/// services billed by date with what insurance paid and adjusted and what the
/// patient owes, payments made, and statement PDFs. Read-only: it never pays
/// or changes anything. Unofficial.
#[derive(Parser, Debug)]
#[command(name = BIN, version, about, long_about = None)]
pub struct Cli {
    #[command(flatten)]
    pub common: CommonArgs,

    /// Override the config file location.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[command(flatten)]
    pub profile: ProfileFlag<Help>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// The PerYourHealth sign-in (One Healthcare ID), one per --profile.
    #[command(subcommand)]
    Auth(AuthCmd),
    /// The logins: one profile per One Healthcare ID: list, add,
    /// rename and remove them, and list what no profile has
    /// (profile-list/v1, profile-change/v1, profile-leftovers/v1).
    #[command(subcommand)]
    Profiles(ProfilesWithoutAdopt),
    /// One read of PerYourHealth as --profile <NAME>: `GET <PATH>` on
    /// www.peryourhealth.com, printed as it answers. Read-only: the sign-in,
    /// sign-out and payment paths are refused before a request is sent.
    Api(ApiArgs),
    /// Non-secret settings: the config file and the profiles in it.
    #[command(subcommand)]
    Config(ConfigCmd),
    /// Update to the latest release from GitHub.
    SelfUpdate(SelfUpdateArgs),
    /// Print a shell completion script.
    Completions { shell: Shell },
    /// Machine-readable capability discovery (cli-info/v1).
    Info,
}

/// `peryourhealth api GET <PATH>`: cli-common's `ApiArgs` offers writes, and
/// peryourhealth only reads.
#[derive(Args, Debug, Clone)]
pub struct ApiArgs {
    /// GET (any case): the only method sent.
    #[arg(value_enum, ignore_case = true)]
    pub method: ApiMethod,
    /// A path on https://www.peryourhealth.com (leading /), or a URL on it.
    pub path: String,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiMethod {
    #[value(name = "GET")]
    Get,
}

#[derive(Subcommand, Debug)]
pub enum AuthCmd {
    /// Sign in to PerYourHealth as --profile <NAME> and keep the session in
    /// peryourhealth's vault: encrypted files under
    /// ~/.config/peryourhealth/vault/, sealed with a key held in the OS
    /// keychain (auth-login/v1).
    ///
    /// --browser opens a Chrome window on www.peryourhealth.com in the
    /// profile's own browser profile. There the patient enters the
    /// PerYourHealth ID from a statement, continues to One Healthcare ID and
    /// signs in (user name, password and the code One Healthcare ID sends).
    /// --stdin reads the Cookie header of a www.peryourhealth.com request,
    /// copied from a signed-in browser's DevTools, with --user-agent from the
    /// same request. One read checks the session before it is stored, unless
    /// --no-verify.
    Login(LoginCmd),
    /// Whether the profile's session is stored and when it was captured
    /// (auth-status/v1). Sends no request.
    Status,
    /// Remove the profile's stored session, then the browser profile its
    /// --browser sign-in keeps (auth-logout/v1).
    Logout,
    /// Remove every stored session from the vault, whichever --config it is
    /// of, and the vault's key from the keychain (auth-reset/v1): the way out
    /// when the key is lost or damaged. Asks first; without a terminal it needs --force
    /// (exit 6).
    Reset {
        /// Do not ask.
        #[arg(long)]
        force: bool,
    },
    /// Read the vault's key from the keychain past every cache and say whether
    /// macOS had to ask (auth-key/v1). The first command to run after an
    /// install or an update, at the screen, choosing Always Allow. Exit 3
    /// (`key_not_read`) when the key was not given, or `--no-dialog` finds that
    /// the next read would ask. Takes no --profile.
    Key(pk_cli_auth::key::KeyArgs),
}

// The family's login flags with `--browser` beside them (DESIGN.md §2.2).
// A plain comment: a doc comment here would replace `auth login`'s about.
#[derive(Args, Debug)]
pub struct LoginCmd {
    #[command(flatten)]
    pub login: LoginArgs,
    #[command(flatten)]
    pub browser: BrowserArgs,
    /// With --stdin or --from-env: the User-Agent of the browser the Cookie
    /// header was copied from, sent with the check and every later read.
    #[arg(long, value_name = "UA")]
    pub user_agent: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum ConfigCmd {
    /// Print the config file path.
    Path,
    /// Show the effective configuration.
    Show,
}

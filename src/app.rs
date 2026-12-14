//! The commands: argument checks, which profile, and output.

use clap::{CommandFactory, Parser};
use pk_cli_config::profile::command::{run_without_adopt, update_in, Change, DropEntry, ProfileHost};
use pk_cli_config::profile::leftovers::{Leftover, Leftovers, LeftoversArgs};
use pk_cli_config::profile::{Profiles, StoredProfile};
use pk_cli_config::ConfigStore;
use pk_cli_core::info::{AuthInfo, CliInfo};
use pk_cli_core::{output, CliError};
use pk_cli_selfupdate::Updater;
use pk_med_records::{refuse_profile, require_profile, EarlierSignIns};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cli::*;
use crate::portal::{Env, Site};

const REPO: &str = "own-your-health/peryourhealth-cli";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The PerYourHealth logins, one per One Healthcare ID (`peryourhealth profiles add <NAME>`).
    #[serde(default, skip_serializing_if = "Profiles::is_empty")]
    pub profiles: Profiles,
}

pub fn main() {
    // A reader that closes the pipe early (`peryourhealth api GET ... | head`)
    // ends the process quietly, as it does any Unix tool.
    #[cfg(unix)]
    // SAFETY: called first, before any thread starts; it only resets the
    // disposition Rust's runtime set for SIGPIPE back to the default.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let cli = Cli::parse();
    match run(&cli) {
        Ok(0) => {}
        Ok(code) => std::process::exit(code),
        Err(e) => std::process::exit(output::fail(&e, cli.common.json)),
    }
}

/// `auth key`: the vault's key read past every cache, with a lost key naming
/// `auth reset`, as every other read does. Its report is printed here, and its
/// exit code returned for `main` to end with.
pub fn auth_key(cli: &Cli, args: &pk_cli_auth::key::KeyArgs) -> Result<i32, CliError> {
    no_profile(cli, "auth key")?;
    let store = crate::session::SessionStore::open()?;
    let check = store.vault().check_key(args)?.map_failure(crate::session::lost_key);
    Ok(check.emit(cli.common.json))
}

/// For a command that uses no one profile's sign-in: `--profile` is exit 2.
fn no_profile(cli: &Cli, command: &str) -> Result<(), CliError> {
    refuse_profile(cli.profile.profile.as_deref(), BIN, command)
}

fn store(cli: &Cli) -> ConfigStore {
    ConfigStore::new(BIN).with_override(cli.config.clone())
}

fn note(cli: &Cli, msg: &str) {
    if !cli.common.quiet {
        eprintln!("{msg}");
    }
}

/// The process's exit code: 0, or an incomplete stream's error code.
pub fn run(cli: &Cli) -> Result<i32, CliError> {
    let profiles = || configured(&store(cli));
    // The login `--profile` names, which must be configured: exit 2 otherwise,
    // before any keychain read or request.
    let signed_in = || {
        let given = cli.profile.profile.as_deref();
        require_profile(given, &profiles()?, BIN, EarlierSignIns::Never)
    };
    match &cli.command {
        Command::Auth(cmd) => {
            let (json, quiet) = (cli.common.json, cli.common.quiet);
            match cmd {
                AuthCmd::Key(args) => return auth_key(cli, args),
                AuthCmd::Reset { force } => {
                    no_profile(cli, "auth reset")?;
                    crate::auth::reset(*force, cli.common.interactive(), json, quiet, profiles)?;
                }
                AuthCmd::Login(args) => crate::auth::login(args, &signed_in()?, json, quiet, profiles)?,
                AuthCmd::Status => crate::auth::status(&signed_in()?, json, quiet)?,
                AuthCmd::Logout => crate::auth::logout(&signed_in()?, json, quiet)?,
            }
        }
        Command::Profiles(cmd) => {
            no_profile(cli, "profiles")?;
            run_without_adopt(cmd, &Host(&store(cli)), &cli.common)?;
        }
        Command::Config(cmd) => {
            no_profile(cli, "config")?;
            config(cli, cmd)?;
        }
        Command::Api(args) => {
            let path = crate::client::api_path(&args.path)?;
            let profile = signed_in()?;
            let env = Env::for_binary(store(cli))?;
            let site = Site::open(&env, &profile)?;
            let answer = site.api(&path)?;
            site.finish_quietly();
            print_api(cli, &answer);
        }
        Command::SelfUpdate(args) => {
            no_profile(cli, "self-update")?;
            Updater {
                repo: REPO.into(),
                binary: BIN.into(),
                target: env!("BUILD_TARGET").into(),
                current: env!("CARGO_PKG_VERSION").into(),
            }
            .run(args, cli.common.json, cli.common.quiet)?;
        }
        Command::Completions { shell } => {
            no_profile(cli, "completions")?;
            clap_complete::generate(*shell, &mut Cli::command(), BIN, &mut std::io::stdout());
        }
        Command::Info => {
            no_profile(cli, "info")?;
            output::json(&serde_json::to_value(info()).expect("CliInfo serializes"));
        }
    }
    Ok(0)
}

/// `info --json` (cli-info/v1).
pub fn info() -> CliInfo {
    CliInfo::new(
        BIN,
        env!("CARGO_PKG_VERSION"),
        &format!("https://github.com/{REPO}"),
        AuthInfo {
            required: true,
            method: "browser-session".into(),
            login_hint: Some(format!("{BIN} auth login --browser --profile <NAME>")),
        },
        &[
            "profiles",
            "api",
            // Every login command takes --profile.
            pk_med_records::LOGIN_PROFILES,
        ],
    )
}

/// `api`'s answer: a JSON answer as JSON, a page as its text. With --json,
/// one `api-response/v1` document: status, content type, and the body as
/// JSON or text.
fn print_api(cli: &Cli, a: &crate::client::Answer) {
    let json_body = a
        .content_type
        .as_deref()
        .is_some_and(|t| t.contains("json"))
        .then(|| serde_json::from_slice::<serde_json::Value>(&a.body).ok())
        .flatten();
    if cli.common.json {
        let body = json_body.unwrap_or_else(|| String::from_utf8_lossy(&a.body).into_owned().into());
        output::json(&json!({
            "schema": "api-response/v1",
            "status": a.status,
            "content_type": a.content_type,
            "body": body,
        }));
    } else if let Some(v) = json_body {
        output::json(&v);
    } else {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(&a.body);
        if !a.body.ends_with(b"\n") {
            let _ = out.write_all(b"\n");
        }
    }
}

// -------------------------------------------------------------- profiles

/// The profiles in the config as it is now.
pub(crate) fn configured(store: &ConfigStore) -> Result<Profiles, CliError> {
    Ok(store.load::<Config>()?.profiles)
}

/// What peryourhealth keeps for a profile beside its config entry: the vault entry
/// and the browser profile, under its storage name.
struct Host<'a>(&'a ConfigStore);

impl ProfileHost for Host<'_> {
    type Help = Help;
    fn bin(&self) -> &str {
        BIN
    }
    fn load(&self) -> Result<Profiles, CliError> {
        configured(self.0)
    }
    fn save(&self, profiles: &Profiles) -> Result<(), CliError> {
        self.update(&mut |now| {
            *now = profiles.clone();
            Ok(())
        })
    }
    fn update(&self, change: Change<'_>) -> Result<(), CliError> {
        update_in(self.0, |cfg: &mut Config| &mut cfg.profiles, change)
    }
    fn remove_data(&self, gone: &StoredProfile, drop_entry: DropEntry<'_>) -> Result<(), CliError> {
        crate::auth::remove_login(gone, drop_entry)
    }
    fn leftovers(&self, args: &LeftoversArgs, found: &mut Leftovers) -> Result<(), CliError> {
        crate::auth::leftovers(args, found)
    }
    fn remove_leftover(&self, left: &Leftover) -> Result<(), CliError> {
        crate::auth::remove_leftover(left)
    }
}

// ---------------------------------------------------------------- config

fn config(cli: &Cli, cmd: &ConfigCmd) -> Result<(), CliError> {
    let store = store(cli);
    match cmd {
        ConfigCmd::Path => {
            let path = store.path()?;
            if cli.common.json {
                output::json(&json!({ "schema": "config-path/v1", "path": path.display().to_string() }));
            } else {
                println!("{}", path.display());
            }
        }
        ConfigCmd::Show => {
            let cfg: Config = store.load()?;
            let mut v = serde_json::to_value(&cfg).unwrap_or_default();
            if cli.common.json {
                v["schema"] = "config/v1".into();
                output::json(&v);
            } else if v.as_object().is_some_and(|o| o.is_empty()) {
                note(
                    cli,
                    &format!("no settings; profiles are added with `{BIN} profiles add <NAME>`"),
                );
            } else {
                output::render(&v);
            }
        }
    }
    Ok(())
}

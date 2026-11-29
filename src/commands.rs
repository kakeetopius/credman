use std::{env::var_os, path::Path};

use anyhow::{Context, anyhow};
use clap::CommandFactory;
use clap_complete::generate;
use rusqlite::Connection;

use crate::{
    db,
    util::{
        argparser::{
            AdminCommands, CmanArgs, Commands, InitArgs, KeyCommands, LoginCommands, PullArgs,
        },
        ioutils,
    },
};

mod add;
mod change;
mod delete;
mod export;
mod get;
mod ls;

type Result = std::result::Result<(), anyhow::Error>;

const DB_ENV_VAR: &str = "CMAN_DBFILE";
const REMOTE_DB_ENV_VAR: &str = "CMAN_DBURL";
const CMAN_PASSWD_FILE: &str = "CMAN_PASSWD_FILE";

pub fn run_command(args: CmanArgs) -> Result {
    match &args.command {
        Commands::Init(args) => return run_init(args),
        Commands::Pull(args) => return run_pull(args),
        Commands::Completions { shell } => {
            let mut cmd = CmanArgs::command();
            generate(*shell, &mut cmd, "cman", &mut std::io::stdout());
            return Ok(());
        }
        _ => {}
    }

    let dbcon = db::get_db_con(
        &get_db_path(args.db_file)?,
        try_get_decryption_pass(args.passwd_file)?,
    )?;

    match &args.command {
        Commands::Login { command } => run_login_cmd(command, &dbcon),
        Commands::Key { command } => run_key_cmd(command, &dbcon),
        Commands::Export(a) => export::run_export_all(a, &dbcon),
        Commands::Ls => ls::run_list_all(&dbcon),
        Commands::Import(args) => add::run_import_secrets(&args.file, args.passlen, &dbcon),
        Commands::Admin { commands } => run_admin_tasks(commands, &dbcon),
        _ => Ok(()),
    }
}

fn run_init(args: &InitArgs) -> Result {
    let path = match &args.path {
        Some(p) => p.clone(),
        None => match get_db_path_from_env() {
            None => {
                return Err(anyhow!(format!(
                    "Could not get Database file path. Try setting the {} environment variable.",
                    DB_ENV_VAR
                )));
            }
            Some(p) => p,
        },
    };

    db::create_new_db(&path)?;
    Ok(())
}

fn run_login_cmd(command: &LoginCommands, dbcon: &Connection) -> Result {
    match command {
        LoginCommands::Add(args) => add::run_add_login(args, dbcon),
        LoginCommands::Get(args) => get::run_get_login_entries(args, dbcon),
        LoginCommands::Change(args) => change::run_change_login(args, dbcon),
        LoginCommands::Delete(args) => delete::run_delete_login_cred(args, dbcon),
        LoginCommands::Export(args) => export::run_export_logins(args, dbcon),
        LoginCommands::Ls => ls::run_list_logins(dbcon),
    }
}

fn run_key_cmd(command: &KeyCommands, dbcon: &Connection) -> Result {
    match command {
        KeyCommands::Add(args) => add::run_add_key(args, dbcon),
        KeyCommands::Get(args) => get::run_get_key_entries(args, dbcon),
        KeyCommands::Change(args) => change::run_change_key(args, dbcon),
        KeyCommands::Delete(args) => delete::run_delete_key(args, dbcon),
        KeyCommands::Export(args) => export::run_export_keys(args, dbcon),
        KeyCommands::Ls => ls::run_list_keys(dbcon),
    }
}

fn run_admin_tasks(command: &AdminCommands, dbcon: &Connection) -> Result {
    match command {
        AdminCommands::ChangeMaster => {
            db::change_db_password(dbcon)?;
            println!("Master Password Changed Successfully");
            Ok(())
        }
    }
}

fn run_pull(args: &PullArgs) -> Result {
    let url = match &args.url {
        Some(u) => u.clone(),
        None => {
            let env_url = var_os(REMOTE_DB_ENV_VAR).and_then(|v| v.into_string().ok());
            match env_url {
                Some(u) => u,
                None => {
                    return Err(anyhow!(format!(
                        "Could not determine remote url to use. Either provide it via the --url flag or set it using the {} environmnet variable.",
                        REMOTE_DB_ENV_VAR
                    )));
                }
            }
        }
    };

    let dbpath = match &args.out {
        Some(p) => p.clone(),
        None => match get_db_path_from_env() {
            Some(p) => p,
            None => {
                return Err(anyhow!(format!(
                    "Could not determine where to save the database. Try setting the {} environmnet variable or pass the file path with the --out flag.",
                    DB_ENV_VAR
                )));
            }
        },
    };

    if Path::new(&dbpath).exists() {
        let opt = ioutils::get_user_confirmation(&format!(
            "Are you sure you want to replace the credential database at {}",
            dbpath
        ))?;
        if !opt {
            return Ok(());
        }
    }

    let spinner = ioutils::new_spinner("Fetching Database......".into());

    let client = reqwest::blocking::Client::new();
    let mut response = client.get(url).send()?;

    let mut db = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(dbpath)?;

    std::io::copy(&mut response, &mut db)?;

    spinner.finish_with_message("Pull Done");
    Ok(())
}

fn get_db_path(db_file: Option<String>) -> anyhow::Result<String> {
    let dbpath = match db_file {
        Some(path) => path,
        None => match get_db_path_from_env() {
            Some(env_path) => env_path,
            None => {
                std::env::home_dir()
                    .context("Failed to get user's home directory when trying to get the credential database path")?
                    .join(".creds.db")
                    .to_string_lossy()
                    .to_string()
            }
        },
    };

    Ok(dbpath)
}

fn get_db_path_from_env() -> Option<String> {
    let path = var_os(DB_ENV_VAR).and_then(|v| v.into_string().ok());

    if let Some(credman_path) = path
        && !credman_path.is_empty()
    {
        return Some(credman_path);
    }

    None
}

// this func will try to get the decryption password from the file 'file' if 'file' is Some() else
// it will use the file name specified by env var CMAN_PASSWD_FILE.
// It will return Ok(None) if the file got via the argument 'file' or via the CMAN_PASSWD_FILE
// doesn't exist or if the argument 'file' is None and CMAN_PASSWD_FILE is not set.
fn try_get_decryption_pass(file: Option<String>) -> anyhow::Result<Option<String>> {
    let file = match file {
        Some(f) => f,
        None => match var_os(CMAN_PASSWD_FILE).and_then(|v| v.into_string().ok()) {
            Some(path) => path,
            None => return Ok(None),
        },
    };

    if !Path::new(&file).exists() {
        return Ok(None);
    }

    let content = std::fs::read_to_string(&file)
        .context(format!("Could not read the password file {file}"))?;

    if let Some(pass) = content.lines().next() {
        return Ok(Some(pass.to_owned()));
    }

    Err(anyhow!("The password file contains no password"))
}

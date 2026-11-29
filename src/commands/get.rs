use anyhow::anyhow;
use rusqlite::Connection;
use serde_json;

use crate::{
    commands::Result,
    db,
    objects::{KeyDetails, LoginDetails},
    util::{
        argparser::{GetKeyArgs, GetLoginArgs, KeyField, LoginField},
        ioutils::{get_multiple_selections_from_terminal, get_terminal_input_with_suggestions},
    },
};

pub fn run_get_login_entries(args: &GetLoginArgs, dbcon: &Connection) -> Result {
    let entries = match &args.names {
        Some(n) => get_accounts(n, dbcon)?,
        None => {
            if args.common.multiple {
                get_login_entry_names_from_user(dbcon)?
            } else {
                vec![get_login_entry_name_from_user(dbcon)?]
            }
        }
    };

    if entries.is_empty() {
        return Ok(());
    }

    // if user requires json we combine everything in a single json object.
    if args.common.json {
        if let Some(fieldtype) = args.field {
            let secrets_fields: Vec<&str> = entries
                .iter()
                .map(|s| s.field(fieldtype).unwrap_or(""))
                .collect();

            let json = if args.common.pretty {
                serde_json::to_string_pretty(&secrets_fields).unwrap_or("".to_string())
            } else {
                serde_json::to_string(&secrets_fields).unwrap_or("".to_string())
            };
            println!("{}", json);
            return Ok(());
        }

        let json = if args.common.pretty {
            serde_json::to_string_pretty(&entries).unwrap_or("".to_string())
        } else {
            serde_json::to_string(&entries).unwrap_or("".to_string())
        };
        println!("{}", json);
        return Ok(());
    }

    entries.iter().for_each(|entry| {
        if let Some(fieldtype) = args.field {
            entry.print_field(fieldtype, !args.common.quiet);
            return;
        }
        entry.print();
    });

    if entries.len() == 1 && !args.common.no_clipboard {
        // send whatever field was requested to clipboard if only 1 secret was requested
        entries[0].send_field_to_clipboard(args.field.unwrap_or(LoginField::Pass))?;
    }

    Ok(())
}

pub fn run_get_key_entries(args: &GetKeyArgs, dbcon: &Connection) -> Result {
    let entries = match &args.names {
        Some(n) => get_keys(n, dbcon)?,
        None => {
            if args.common.multiple {
                get_keys_entry_name_from_user(dbcon)?
            } else {
                vec![get_key_entry_name_from_user(dbcon)?]
            }
        }
    };

    if entries.is_empty() {
        return Ok(());
    }

    // if user requires json we combine everything in a single json object.
    if args.common.json {
        if let Some(fieldtype) = args.field {
            let secrets_fields: Vec<&str> = entries
                .iter()
                .map(|s| s.field(fieldtype).unwrap_or(""))
                .collect();

            let json = if args.common.pretty {
                serde_json::to_string_pretty(&secrets_fields).unwrap_or("".to_string())
            } else {
                serde_json::to_string(&secrets_fields).unwrap_or("".to_string())
            };
            println!("{}", json);
            return Ok(());
        }

        let json = if args.common.pretty {
            serde_json::to_string_pretty(&entries).unwrap_or("".to_string())
        } else {
            serde_json::to_string(&entries).unwrap_or("".to_string())
        };
        println!("{}", json);
        return Ok(());
    }

    entries.iter().for_each(|entry| {
        if let Some(fieldtype) = args.field {
            entry.print_field(fieldtype, !args.common.quiet);
            return;
        }
        entry.print();
    });

    if entries.len() == 1 && !args.common.no_clipboard {
        // send whatever field was requested to clipboard if only 1 secret was requested
        entries[0].send_field_to_clipboard(args.field.unwrap_or(KeyField::Key))?;
    }
    Ok(())
}

fn get_accounts(accounts: &Vec<String>, dbcon: &Connection) -> anyhow::Result<Vec<LoginDetails>> {
    let mut account_objs: Vec<LoginDetails> = Vec::new();
    let mut errors: Vec<anyhow::Error> = Vec::new();

    for account in accounts {
        let account = db::get_account_from_db(account, dbcon);
        match account {
            Ok(a) => account_objs.push(a),
            Err(e) => errors.push(e),
        }
    }
    if !errors.is_empty() {
        for e in errors {
            eprintln!("{}", e);
        }
        eprintln!();
    }
    Ok(account_objs)
}

fn get_keys(keys: &Vec<String>, dbcon: &Connection) -> anyhow::Result<Vec<KeyDetails>> {
    let mut key_objs: Vec<KeyDetails> = Vec::new();
    let mut errors: Vec<anyhow::Error> = Vec::new();

    for key in keys {
        let got_key = db::get_key_from_db(key, dbcon);
        match got_key {
            Ok(key) => key_objs.push(key),
            Err(e) => errors.push(e),
        }
    }
    if !errors.is_empty() {
        for e in errors {
            eprintln!("{}", e);
        }
        eprintln!();
    }
    Ok(key_objs)
}

pub fn get_login_entry_name_from_user(dbcon: &Connection) -> anyhow::Result<LoginDetails> {
    let all_accounts = db::get_all_accounts_from_db(dbcon)?;
    if all_accounts.is_empty() {
        return Err(anyhow!(
            "No accounts added yet. Use cman add <account_name> to add your first account. See cman add --help for more details."
        ));
    }
    get_terminal_input_with_suggestions("Enter the account name", all_accounts)
}

pub fn get_key_entry_name_from_user(dbcon: &Connection) -> anyhow::Result<KeyDetails> {
    let all_keys = db::get_all_keys_from_db(dbcon)?;
    if all_keys.is_empty() {
        return Err(anyhow!(
            "No keys added yet. Use cman add <key_name> to add your first key. See cman add --help for more details."
        ));
    }
    get_terminal_input_with_suggestions("Enter the key name", all_keys)
}

pub fn get_login_entry_names_from_user(dbcon: &Connection) -> anyhow::Result<Vec<LoginDetails>> {
    let all_accounts = db::get_all_accounts_from_db(dbcon)?;
    if all_accounts.is_empty() {
        return Err(anyhow!(
            "No accounts added yet. Use cman add <account_name> to add your first account. See cman add --help for more details."
        ));
    }

    get_multiple_selections_from_terminal("Select accounts", all_accounts)
}

pub fn get_keys_entry_name_from_user(dbcon: &Connection) -> anyhow::Result<Vec<KeyDetails>> {
    let all_keys = db::get_all_keys_from_db(dbcon)?;
    if all_keys.is_empty() {
        return Err(anyhow!(
            "No keys added yet. Use cman add <key_name> to add your first key. See cman add --help for more details."
        ));
    }
    get_multiple_selections_from_terminal("Select Keys", all_keys)
}

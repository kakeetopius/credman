use anyhow::anyhow;
use rusqlite::Connection;

use crate::{
    commands::{
        Result,
        get::{get_key_entry_name_from_user, get_login_entry_name_from_user},
    },
    db,
    util::{
        argparser::{ChangeKeyArgs, ChangeLoginArgs, KeyField, LoginField},
        ioutils::{get_terminal_input, get_user_confirmation},
        passgen,
    },
};

pub fn run_change_login(args: &ChangeLoginArgs, dbcon: &Connection) -> Result {
    let sec_name = match &args.name {
        Some(s) => s.clone(),
        None => get_login_entry_name_from_user(dbcon)?.account_name,
    };

    let exists = db::check_account_exists(&sec_name, dbcon)?;
    if !exists {
        return Err(anyhow!(format!("Account '{}' does not exist", sec_name)));
    }

    let fieldtype = args.field.unwrap_or(LoginField::Pass);

    let new_value = match &args.value {
        Some(v) => v.to_owned(),
        None => match fieldtype {
            LoginField::User => get_terminal_input("Enter new user name", false, false)?,
            LoginField::Name => {
                let input =
                    get_terminal_input("Enter new name for the login credential", false, false)?;
                let exists = db::check_account_exists(&input, dbcon)?;
                if exists {
                    return Err(anyhow!(format!(
                        "Account with name '{}' already exists",
                        input
                    )));
                }
                if input == "master" {
                    return Err(anyhow!(
                        "Cannot change name to \"master\" because it reserved for master password."
                    ));
                }
                input
            }
            LoginField::Pass => {
                let opt =
                    get_user_confirmation("Are you sure you want to change the password(yes/no)")?;

                if !opt {
                    return Ok(());
                }

                if args.no_auto {
                    get_terminal_input("Enter new password", true, true)?
                } else {
                    passgen::get_random_pass(args.len)?
                }
            }
        },
    };

    db::change_db_account_field(&sec_name, fieldtype, &new_value, dbcon)?;
    println!("Changed Successfully");
    Ok(())
}

pub fn run_change_key(args: &ChangeKeyArgs, dbcon: &Connection) -> Result {
    let sec_name = match &args.name {
        Some(s) => s.clone(),
        None => get_key_entry_name_from_user(dbcon)?.key_name,
    };
    let exists = db::check_key_exists(&sec_name, dbcon)?;
    if !exists {
        return Err(anyhow!(format!("Key '{}' does not exist", sec_name)));
    }

    let fieldtype = args.field.unwrap_or(KeyField::Key);
    let new_value = match &args.value {
        Some(v) => v.to_owned(),
        None => match fieldtype {
            KeyField::Name => {
                let input = get_terminal_input("Enter new name for the key", false, false)?;
                let exists = db::check_key_exists(&input, dbcon)?;
                if exists {
                    return Err(anyhow!(format!(
                        "Key with name '{}' already exists",
                        sec_name
                    )));
                }
                if input == "master" {
                    return Err(anyhow!(
                        "Cannot change name to \"master\" because it reserved for master password."
                    ));
                }
                input
            }
            KeyField::Desc => {
                get_terminal_input("Enter new description for the Key key", false, false)?
            }
            KeyField::User => get_terminal_input("Enter new user name", false, false)?,
            KeyField::Key => get_terminal_input("Enter the new value of the key", false, false)?,
        },
    };

    db::change_db_key_field(&sec_name, fieldtype, &new_value, dbcon)?;
    println!("Changed Successfully");
    Ok(())
}

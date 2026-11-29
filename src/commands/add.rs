use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::{Context, anyhow};
use rusqlite::Connection;

use crate::{
    commands::Result,
    db,
    objects::{KeyDetails, LoginDetails},
    util::{
        argparser::{AddKeyArgs, AddLoginArgs},
        ioutils::get_terminal_input,
        passgen,
    },
};

pub fn run_add_login(args: &AddLoginArgs, dbcon: &Connection) -> Result {
    let name = args
        .name
        .clone()
        .context("The name for the new login credential cannot be empty")?;

    if name == "master" {
        return Err(anyhow!(
            "Cannot use the name 'master' because it is reserved for the master password."
        ));
    }

    let exists = db::check_account_exists(&name, dbcon)?;
    if exists {
        return Err(anyhow!(format!("Account '{}' already exists", name)));
    }

    let user_name = match &args.user {
        Some(u) => u.to_owned(),
        None => get_terminal_input("Enter username for the account", false, false)?,
    };

    let pass = match &args.password {
        Some(p) => p.to_owned(),
        None => {
            if args.no_auto {
                get_terminal_input("Enter Password", true, true)?
            } else {
                passgen::get_random_pass(args.len)?
            }
        }
    };

    db::add_account_to_db(
        &LoginDetails {
            account_name: name.to_string(),
            user_name,
            password: pass,
            ..Default::default()
        },
        dbcon,
    )?;
    println!("Added Successfully");
    Ok(())
}

pub fn run_add_key(args: &AddKeyArgs, dbcon: &Connection) -> Result {
    let name = args
        .name
        .clone()
        .context("The name for the new key cannot be empty")?;

    if name == "master" {
        return Err(anyhow!(
            "Cannot use the name 'master' because it is reserved for the master password."
        ));
    }

    let exists = db::check_key_exists(&name, dbcon)?;
    if exists {
        return Err(anyhow!(format!("Key '{}' already exists", name)));
    }

    let user_name = match &args.user {
        Some(u) => u.to_owned(),
        None => get_terminal_input(
            "Enter username for the account associated with Key (if any)",
            false,
            false,
        )?,
    };

    let desc = match &args.description {
        Some(desc) => desc.to_owned(),
        None => get_terminal_input(
            "Enter a short description for the key (optional)",
            false,
            false,
        )?,
    };

    let key_value = match &args.key {
        Some(key) => key.to_owned(),
        None => get_terminal_input("Enter the Key", false, false)?,
    };

    db::add_key_to_db(
        &KeyDetails {
            key_name: name.to_string(),
            description: desc,
            user_name,
            key_value,
            ..Default::default()
        },
        dbcon,
    )?;
    println!("Added Successfully");
    Ok(())
}

pub fn run_import_secrets(batch_file: &str, passlen: Option<usize>, dbcon: &Connection) -> Result {
    let file = File::open(batch_file)?;
    let reader = BufReader::new(file);
    let mut lineno = 1;
    let mut errors: Vec<anyhow::Error> = Vec::new();
    let mut successfull: Vec<String> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            lineno += 1;
            continue;
        }
        let fields: Vec<_> = line.split(",").collect();

        if fields[0] == "login" {
            let result = add_acc_from_file_line(dbcon, &fields, lineno, passlen);
            match result {
                Ok(name) => successfull.push(name),
                Err(e) => errors.push(e),
            }
        } else if fields[0] == "key" {
            let result = add_key_from_file_line(dbcon, &fields, lineno);
            match result {
                Ok(name) => successfull.push(name),
                Err(e) => errors.push(e),
            }
        } else {
            errors.push(anyhow!(format!(
                "Line {}: First field should be 'login' or 'key'\n",
                lineno
            )));
        }
        lineno += 1;
    }

    if !errors.is_empty() {
        println!("Got some errors:\n");
        errors.iter().for_each(|e| println!("{}", e));
        println!("\nUse cman add --help for more details");
    }
    if !successfull.is_empty() {
        println!("\nSuccessfully added:");
        successfull.iter().for_each(|n| println!("{}", n));
    }
    Ok(())
}

pub fn add_acc_from_file_line(
    dbcon: &Connection,
    fields: &[&str],
    lineno: i32,
    passlen: Option<usize>,
) -> anyhow::Result<String> {
    if fields.len() != 4 {
        return Err(anyhow!(format!("Line {}: Wrong number of fields", lineno)));
    }
    let (account_name, user_name) = (fields[1], fields[2]);
    let pass = if fields[3] == "?" {
        passgen::get_random_pass(passlen)?
    } else {
        fields[3].to_string()
    };

    let exists = db::check_account_exists(account_name, dbcon)?;
    if exists {
        return Err(anyhow!(format!(
            "Line {}: Account '{}' already exists",
            lineno, account_name
        )));
    } else if account_name == "master" {
        return Err(anyhow!(format!(
            "Line {}: Account name cannot be 'master'.",
            lineno
        )));
    } else if account_name.is_empty() {
        return Err(anyhow!(format!(
            "Line {}: Account name cannot be empty.",
            lineno
        )));
    } else if pass.is_empty() {
        return Err(anyhow!(format!(
            "Line {}: No password provided. Use ? as the password if password generation for the account is required.",
            lineno
        )));
    }

    let acc = LoginDetails {
        account_name: account_name.to_string(),
        user_name: user_name.to_string(),
        password: pass,
        ..Default::default()
    };

    db::add_account_to_db(&acc, dbcon)?;

    Ok(acc.account_name)
}

fn add_key_from_file_line(
    dbcon: &Connection,
    fields: &[&str],
    lineno: i32,
) -> anyhow::Result<String> {
    if fields.len() != 5 {
        return Err(anyhow!(format!("Line {}: Wrong number of fields", lineno)));
    }

    let (key_name, user_name, description, key_value) =
        (fields[1], fields[2], fields[3], fields[4]);

    let exists = db::check_key_exists(fields[1], dbcon)?;
    if exists {
        return Err(anyhow!(format!(
            "Line {}: Key '{}' already exists",
            lineno, key_name
        )));
    } else if key_name == "master" {
        return Err(anyhow!(format!(
            "Line {}: Key name cannot be 'master'.",
            lineno
        )));
    } else if key_name.is_empty() {
        return Err(anyhow!(format!(
            "Line {}: Key name cannot be empty.",
            lineno
        )));
    } else if key_value.is_empty() {
        return Err(anyhow!(format!("Line {}: No Key provided", lineno)));
    }

    let key = KeyDetails {
        key_name: key_name.to_string(),
        user_name: user_name.to_string(),
        description: description.to_string(),
        key_value: key_value.to_string(),
        ..Default::default()
    };

    db::add_key_to_db(&key, dbcon)?;

    Ok(key.key_name)
}

use rusqlite::Connection;

use crate::{db, objects::VaultEntry};

pub fn run_list_all(dbcon: &Connection) -> anyhow::Result<()> {
    let mut entries = Vec::<VaultEntry>::new();
    entries.extend(
        db::get_all_accounts_from_db(dbcon)?
            .into_iter()
            .map(VaultEntry::from),
    );
    entries.extend(
        db::get_all_keys_from_db(dbcon)?
            .into_iter()
            .map(VaultEntry::from),
    );

    for entry in entries {
        entry.print();
    }
    Ok(())
}

pub fn run_list_logins(dbcon: &Connection) -> anyhow::Result<()> {
    db::get_all_accounts_from_db(dbcon)?
        .iter()
        .for_each(|entry| entry.print());
    Ok(())
}

pub fn run_list_keys(dbcon: &Connection) -> anyhow::Result<()> {
    db::get_all_keys_from_db(dbcon)?
        .iter()
        .for_each(|entry| entry.print());
    Ok(())
}

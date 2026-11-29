use std::{fs, io, io::Write};

use crate::{
    commands::{Connection, Result},
    db,
    objects::VaultEntry,
    util::argparser::{ExportArgs, ExportFormats},
};

pub fn run_export_all(args: &ExportArgs, dbcon: &Connection) -> Result {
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

    export_entries(args, entries)
}

pub fn run_export_logins(args: &ExportArgs, dbcon: &Connection) -> Result {
    let login_entries = db::get_all_accounts_from_db(dbcon)?
        .into_iter()
        .map(VaultEntry::from)
        .collect();

    export_entries(args, login_entries)
}

pub fn run_export_keys(args: &ExportArgs, dbcon: &Connection) -> Result {
    let key_entries = db::get_all_keys_from_db(dbcon)?
        .into_iter()
        .map(VaultEntry::from)
        .collect();

    export_entries(args, key_entries)
}

fn export_entries(args: &ExportArgs, entries: Vec<VaultEntry>) -> Result {
    let mut out: Box<dyn Write> = if let Some(file) = &args.output_file {
        let f = fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(file)?;
        Box::new(f)
    } else {
        Box::new(io::stdout())
    };

    match args.format {
        ExportFormats::Json => export_json(entries, &mut *out, args.pretty),
        ExportFormats::List => export_txt(entries, &mut *out),
    }
}

fn export_txt<W>(secrets: Vec<VaultEntry>, out: &mut W) -> Result
where
    W: Write + ?Sized,
{
    let entry_csvs: Vec<String> = secrets.iter().map(|i| i.to_csv()).collect();

    let output = entry_csvs.join("\n");

    std::io::copy(&mut output.as_bytes(), out)?;

    Ok(())
}

fn export_json<W>(secrets: Vec<VaultEntry>, out: &mut W, pretty: bool) -> Result
where
    W: Write + ?Sized,
{
    if pretty {
        serde_json::to_writer_pretty(out, &secrets)?;
    } else {
        serde_json::to_writer(out, &secrets)?;
    }

    Ok(())
}

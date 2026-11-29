use clap::Parser;
use credman::{commands::run_command, util::argparser};

fn main() -> anyhow::Result<()> {
    let cli_args = argparser::CmanArgs::parse();
    run_command(cli_args)
}

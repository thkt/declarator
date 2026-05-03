use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "declarator",
    about = "Pre-edit intent declaration sentinel for Claude Code",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Serve,
    Log,
    InstallHooks,
}

fn main() {
    let _cli = Cli::parse();
    eprintln!("declarator: not yet implemented. See Phase 1 Issue on the repository.");
    std::process::exit(1);
}

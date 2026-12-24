use clap::{Parser, Subcommand};
mod app;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    Pack {},
    Restore {},
}

fn main() {
    //let _cli = Cli::parse();
    app::app();
}

use clap::{Parser, Subcommand};

mod commands;
mod types;
mod constants;

#[derive(Parser)]
#[command(name="grass")]
struct CLI {
    #[command(subcommand)]
    command: Commands, 
}

#[derive(Subcommand)]
enum Commands { 
    Init, 
    Add { filepath: String }, 
    Commit  { message : String }
}

fn main() -> std::io::Result<()> { 
    let cli = CLI::parse();

    match cli.command {
        Commands::Init => commands::init::init_repo(),
        Commands::Add { filepath } => commands::add::add_file(filepath),
        Commands::Commit { message } => commands::commit::commit(message)
    }
}
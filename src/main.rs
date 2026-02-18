use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "demo-rust-cli")]
#[command(version = "0.1.0")]
#[command(about = "Demo Rust CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Print version information
    Version,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Version) => {
            println!("demo-rust-cli v0.1.0");
        }
        None => {
            // When no subcommand is provided, show help
            Cli::command().print_help().unwrap();
            println!();
        }
    }
}

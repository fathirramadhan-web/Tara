use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "tara",
    version,
    about = "TARA — Test Android Releases Automatically (Rust + Appium 2 Automation Platform)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Start the TARA Web Platform and API server")]
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _cli = Cli::parse();
    println!("TARA core initialized.");
    Ok(())
}

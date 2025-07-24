use anyhow::Result;
use clap::{Parser, ValueEnum};
use move_binding::move_codegen::MoveCodegen;
use move_binding::SuiNetwork;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[clap(
    name = "move-binding-cli",
    about = "A CLI to generate Rust bindings for Move packages on Sui."
)]
struct Cli {
    /// The network to use.
    #[clap(short, long, value_enum, default_value_t = Network::Mainnet)]
    network: Network,

    /// The address of the Move package.
    #[clap(short, long)]
    package: String,

    /// The alias for the generated module.
    #[clap(short, long)]
    alias: String,

    /// The output file for the generated bindings.
    #[clap(short, long)]
    output: PathBuf,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Network {
    Mainnet,
    Testnet,
}

impl From<Network> for SuiNetwork {
    fn from(network: Network) -> Self {
        match network {
            Network::Mainnet => SuiNetwork::Mainnet,
            Network::Testnet => SuiNetwork::Testnet,
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("Generating bindings for package: {}", cli.package);

    let generated_code = MoveCodegen::expand(
        cli.network.into(),
        &cli.package,
        &cli.alias,
        "crate", // Base path is less relevant for CLI, using "crate"
    )?;

    let formatted_code = prettyplease::unparse(&syn::parse2(generated_code)?);

    if let Some(parent) = cli.output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&cli.output, formatted_code)?;

    println!("Successfully wrote bindings to: {}", cli.output.display());

    Ok(())
}
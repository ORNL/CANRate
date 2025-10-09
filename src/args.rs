use clap::{Parser, ValueEnum};

#[derive(Clone, ValueEnum)]
pub enum Direction {
    Tx,
    Rx,
}

#[derive(Parser)]
#[command(version)]
pub struct Args {
    #[arg(short)]
    pub verbose: bool,

    #[arg(short)]
    pub warn: bool,

    pub interface: String,

    #[arg(value_enum)]
    pub direction: Direction,
}

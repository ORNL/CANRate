use clap::{Parser, ValueEnum};

#[derive(Clone, ValueEnum)]
pub enum Direction {
    Tx,
    Rx,
}

#[derive(Parser)]
#[command(version)]
pub struct Args {
    /// Prints sent/received frames to STDOUT
    #[arg(short, long)]
    pub verbose: bool,

    /// Prints a warning if a frame fails to send or if a received frame does not contain the expected data
    #[arg(short, long)]
    pub warn: bool,

    pub interface: String,

    #[arg(value_enum)]
    pub direction: Direction,
}

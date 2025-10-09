use clap::Parser;

use crate::{
    args::{Args, Direction},
    recv::recv,
    send::send,
};

mod args;
mod recv;
mod send;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let Args {
        verbose,
        warn,
        interface,
        direction,
    } = args;

    match direction {
        Direction::Tx => send(&interface, verbose, warn)?,
        Direction::Rx => recv(&interface, verbose, warn)?,
    }

    Ok(())
}

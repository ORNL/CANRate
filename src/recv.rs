use std::{
    io::{Write, stdout},
    time::{Duration, Instant},
};

use anyhow::Context;
use socketcan::{CanSocket, EmbeddedFrame, Frame, NonBlockingCan, Socket};

pub fn recv(interface: &str, verbose: bool, warn: bool) -> anyhow::Result<()> {
    let mut socket = CanSocket::open(interface).context("failed to open CAN interface")?;
    socket.set_nonblocking(true)?;

    let one_second = Duration::from_secs(1);

    let mut n: u32 = 0;
    let mut received: u64 = 0;
    let mut max_fps: f64 = 0.0;
    let mut start = Instant::now();
    loop {
        let elapsed = start.elapsed();
        if elapsed >= one_second {
            let fps = received as f64 / elapsed.as_secs_f64();
            max_fps = max_fps.max(fps);

            print!(
                "\r                                                                                \r"
            );
            print!("{fps:.0} FPS | {max_fps:.0}");
            stdout().flush().unwrap();

            received = 0;
            start = Instant::now();
        }

        let frame = match socket.receive() {
            Ok(v) => v,
            Err(nb::Error::WouldBlock) => continue,
            Err(nb::Error::Other(e)) => {
                if warn {
                    println!("Failed to receive CAN message: {e}");
                }

                continue;
            }
        };

        received += 1;

        let id = frame.raw_id();
        let data = frame.data();
        if verbose {
            print!("{interface} {id:08X}   [{}] ", frame.data().len());
            for b in data {
                print!(" {b:02X}");
            }

            println!();
        }

        if warn {
            if id != n {
                println!("Expected frame with ID {n:08X} but got {id:08X}");
            }

            let checksum = id
                .to_le_bytes()
                .into_iter()
                .reduce(|acc, b| acc ^ b)
                .unwrap();

            for (i, byte) in data.iter().enumerate() {
                if data[i] != checksum {
                    println!(
                        "Expected frame with ID {id:08X} at index {i} to be {checksum:02X} but got {:02X}",
                        byte
                    );
                }
            }
        }

        n += 1;
        if n > 0x1FFF_FFFF {
            n = 0;
        }
    }
}

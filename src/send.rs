use std::{
    io::{Write, stdout},
    thread::sleep,
    time::{Duration, Instant},
};

use anyhow::Context;
use socketcan::{CanDataFrame, CanSocket, EmbeddedFrame, ExtendedId, Socket, id::CAN_MAX_DLEN};

pub fn send(interface: &str, verbose: bool, warn: bool) -> anyhow::Result<()> {
    let socket = CanSocket::open(&interface).context("failed to open CAN interface")?;

    let one_second = Duration::from_secs(1);

    let mut n: u32 = 0;

    let mut max_wait = one_second * 2;
    let mut min_wait = Duration::ZERO;
    let mut max_fps: f64 = 0.0;
    let mut min_fps: f64 = 0.0;
    let mut status = String::from("0 FPS (0 / 0) | 1000000000ns (1000000000 / 0)");
    loop {
        let wait = (max_wait - min_wait) / 2 + min_wait;
        let mut was_error = false;
        let mut sent: u64 = 0;
        let start = Instant::now();
        while start.elapsed() < one_second {
            if n > 0x1FFF_FFFF {
                n = 0;
            }

            let checksum = n
                .to_le_bytes()
                .into_iter()
                .reduce(|acc, b| acc ^ b)
                .unwrap();

            let id = unsafe { ExtendedId::new_unchecked(n) };
            let data = [checksum; CAN_MAX_DLEN];
            let frame = CanDataFrame::new(id, &data).unwrap();

            if let Err(e) = socket.write_frame(&frame) {
                was_error = true;
                min_wait = wait + Duration::from_nanos(1);

                if warn {
                    print!(
                        "\r                                                                                "
                    );
                    println!("\rFailed to send CAN frame: {e}");
                }

                break;
            }
            sent += 1;

            if verbose {
                print!(
                    "\r                                                                                "
                );
                print!("\r{interface} {n:08X}   [{}] ", data.len());
                for b in data {
                    print!(" {b:02X}");
                }

                println!();
                print!("{status}");
                stdout().flush().unwrap();
            }

            if !wait.is_zero() {
                sleep(wait);
            }

            n += 1;
        }

        if max_wait == min_wait {
            break;
        }

        if was_error {
            print!(
                "\r                                                                                "
            );
            println!("\rCooling down for 1 second...");

            status = format!(
                "-- FPS | {max_fps:.0} / {min_fps:.0} -- {}ns | {} / {}",
                wait.as_nanos(),
                max_wait.as_nanos(),
                min_wait.as_nanos()
            );

            print!("\r{status}");
            stdout().flush().unwrap();
            sleep(one_second);
        } else {
            max_wait = wait;

            let fps = sent as f64 / start.elapsed().as_secs_f64();
            max_fps = max_fps.max(fps);
            min_fps = min_fps.min(fps);

            print!(
                "\r                                                                                "
            );
            status = format!(
                "{fps:.0} FPS | {max_fps:.0} / {min_fps:.0} -- {}ns | {} / {}",
                wait.as_nanos(),
                max_wait.as_nanos(),
                min_wait.as_nanos()
            );
            print!("\r{status}");
            stdout().flush().unwrap();
        }
    }

    print!("\r                                                                                \r");
    if min_wait.is_zero() {
        println!("{interface} can handle at least {max_fps:.0} FPS");
    } else {
        println!("{interface} can handle at most {max_fps:.0} FPS");
    }

    Ok(())
}

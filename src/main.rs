#![windows_subsystem = "windows"]

use std::env;
use std::fs::File;
use std::io::BufReader;

use rodio::{Decoder, OutputStream, Sink};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: playmp3 <file.mp3>");
        std::process::exit(1);
    }

    let file = match File::open(&args[1]) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error opening file: {}", e);
            std::process::exit(1);
        }
    };

    let (_stream, stream_handle) = match OutputStream::try_default() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error initializing audio output: {}", e);
            std::process::exit(1);
        }
    };

    let source = match Decoder::new(BufReader::new(file)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error decoding MP3: {}", e);
            std::process::exit(1);
        }
    };

    let sink = match Sink::try_new(&stream_handle) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error creating audio sink: {}", e);
            std::process::exit(1);
        }
    };

    sink.append(source);
    sink.sleep_until_end();
}

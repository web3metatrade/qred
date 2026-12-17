//! SPDX-License-Identifier: LGPL-3.0-or-later
//! QRED-002 Open Standard CLI (`qred`)
//! Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)

use std::env;
use std::io::{self, Read};
use std::process;

fn print_usage() {
    eprintln!(
        "qred v2.3.0 — QRED-002 Open Standard CLI (Created by Alex Patrut · https://patrut.com)\n\
         License: GNU LGPL-3.0-or-later (https://docs.qred.dev/LICENSE.MD)\n\n\
         Usage:\n\
           qred inspect <QRED_URL_OR_PAYLOAD>   Verify CRC16, header, codec (incl. BROTLI-11) & SHA-256\n\
           qred b10-encode                      Encode stdin bytes to QR-B10 (99.66% Numeric)\n\
           qred b10-decode <B10_DIGITS>         Decode QR-B10 string to raw stdout bytes\n\
           qred b43-encode                      Encode stdin bytes to QR-B43 (98.66% Alnum)\n\
           qred b43-decode <B43_STRING>         Decode QR-B43 string to raw stdout bytes\n\
           qred merkle <HASH1> <HASH2> ...      Compute RFC-6962 SHA-256 Merkle Root"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    match args[1].as_str() {
        "inspect" => {
            let Some(url) = args.get(2) else {
                eprintln!("Error: missing URL or payload");
                process::exit(2);
            };
            match qred_core::inspect_link(url) {
                Ok(info) => {
                    println!("QRED-002 Frame Inspection (Standard by Alex Patrut · patrut.com)");
                    println!("  Version    : v{}", info.version);
                    println!("  Doc Type   : {} ({})", info.doc_type_name(), info.doc_type);
                    println!("  Codec      : {} ({})", info.codec_name(), info.codec);
                    println!("  CRC16-CCITT: {:?}", info.crc_valid);
                    println!("  Signed     : {}", info.is_signed);
                    println!("  Encrypted  : {}", info.is_encrypted);
                    println!("  Binary Size: {} bytes", info.binary_len);
                    println!("  Doc SHA-256: {}", info.doc_hash_sha256);
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    process::exit(1);
                }
            }
        }
        "b10-encode" => {
            let mut buf = Vec::new();
            io::stdin().read_to_end(&mut buf).expect("read stdin");
            println!("{}", qred_core::encode_base10(&buf));
        }
        "b10-decode" => {
            let Some(s) = args.get(2) else {
                eprintln!("Error: missing QR-B10 digits");
                process::exit(2);
            };
            match qred_core::decode_base10(s) {
                Ok(bytes) => {
                    use std::io::Write;
                    io::stdout().write_all(&bytes).expect("write stdout");
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    process::exit(1);
                }
            }
        }
        "b43-encode" => {
            let mut buf = Vec::new();
            io::stdin().read_to_end(&mut buf).expect("read stdin");
            println!("{}", qred_core::encode_base43(&buf));
        }
        "b43-decode" => {
            let Some(s) = args.get(2) else {
                eprintln!("Error: missing QR-B43 string");
                process::exit(2);
            };
            match qred_core::decode_base43(s) {
                Ok(bytes) => {
                    use std::io::Write;
                    io::stdout().write_all(&bytes).expect("write stdout");
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    process::exit(1);
                }
            }
        }
        "merkle" => {
            let hashes: Vec<&str> = args[2..].iter().map(|s| s.as_str()).collect();
            match qred_core::compute_merkle_root(&hashes) {
                Ok(Some(root)) => println!("{root}"),
                Ok(None) => {
                    eprintln!("Error: provide at least one hex docHash");
                    process::exit(2);
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    process::exit(1);
                }
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}

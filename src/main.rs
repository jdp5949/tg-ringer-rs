//! tg-ringer CLI (Rust) — passes all arguments straight through to the native
//! tg-ringer Go binary (downloaded + cached on first use).
//!
//!   tg-ringer login
//!   tg-ringer call +15551234567
//!   tg-ringer msg  +15551234567 "deploy done"

use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match tg_ringer::exec(&args) {
        Ok(code) => exit(code),
        Err(e) => {
            eprintln!("error: {e}");
            exit(1);
        }
    }
}

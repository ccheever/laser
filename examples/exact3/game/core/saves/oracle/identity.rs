// Feed the public API one recorded header (including truncated and
// malformed inputs) per line. The runner compares normal and fault replies.
use exact_game_core::Sim;
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let data = line
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        match Sim::identity_of(&data) {
            Ok(id) => println!("{} {}", id.logic, id.content),
            Err(e) => println!("err {e}"),
        }
    }
}

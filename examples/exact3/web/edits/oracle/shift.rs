extern crate exact_static_web;
#[path = "paint_ranges.rs"]
mod ranges;

use serde_json::json;
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines() {
        let (a, b, t): (String, String, bool) = serde_json::from_str(&line.unwrap()).unwrap();
        println!("{}", json!([a, b, t, ranges::Shift::literal(&a, &b, t)]));
    }
}

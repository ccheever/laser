//! @ref LLP 0049.019#reproduction — read individual rows through the
//! unchanged region parser. No linking, execution, or proof by this probe.
#![allow(dead_code)]
use std::io::{self, BufRead};
type Labels = std::collections::BTreeMap<String, usize>;
type Result<T> = std::result::Result<T, String>;
mod isa;
mod lanes;

fn main() {
    for row in io::stdin().lock().lines() {
        let row = row.unwrap();
        let mut fields = row.split('\t');
        let pc: usize = fields.next().unwrap().parse().unwrap();
        let want = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let mut labels = Labels::new();
        if let Ok(target) = fields.next().unwrap().parse() {
            labels.insert("target".into(), target);
        }
        let mut reason = None;
        let mut found = None;
        for source in fields {
            match isa::parse(source, pc, &labels) {
                Ok((_, word)) if word == want => {
                    found = Some(source);
                    break;
                }
                Ok((_, word)) => reason = Some(format!("different word {word:08x}")),
                Err(msg) if reason.is_none() => reason = Some(msg),
                Err(_) => (),
            }
        }
        match found {
            Some(source) => println!("yes\t{source}"),
            None => println!("no\t{}", reason.unwrap()),
        }
    }
}

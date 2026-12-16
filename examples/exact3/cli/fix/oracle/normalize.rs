#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
mod decode;
use exact_diag::{Action, Applicability, Diagnostic, Fix, Range};
use serde_json::{from_str, from_value, json, Value};
use std::io::{self, BufRead};

fn main() {
    for (i, line) in io::stdin().lock().lines().enumerate() {
        let src = line.unwrap();
        let input: Vec<Value> = from_str(&src).unwrap();
        let stock: Result<Vec<Diagnostic>, _> = input
            .into_iter()
            .enumerate()
            .map(|(j, row)| from_value(row).map_err(|e| (j, e.to_string())))
            .collect();
        let s = src.as_bytes();
        let mut dst = vec![0; 4096 + s.len() * 8];
        let mut t = vec![0; 4 * s.len() + 4];
        let mut b = vec![0; s.len()];
        let mut z = b.clone();
        let mut stack = vec![0; 640];
        let len = k::xcli_fix_normalize(s, &mut b, &mut t, &mut z, &mut stack, &mut dst).unwrap();
        assert!(len >= 4, "{src}: {len}");
        let index = u32::from_le_bytes(dst[..4].try_into().unwrap());
        let answer = &dst[4..len as usize];
        match stock {
            Ok(rows) => {
                assert_eq!(index, u32::MAX, "{i} {src}");
                assert_eq!(decode::records(answer).as_ref(), Some(&rows), "{i} {src}");
                println!("{}", json!([src, u32::MAX, rows]));
            }
            Err((ordinal, message)) => {
                assert_eq!(index as usize, ordinal, "{i} {src}");
                assert_eq!(std::str::from_utf8(answer).unwrap(), message, "{i} {src}");
                println!("{}", json!([src, ordinal, message]));
            }
        }
    }
}

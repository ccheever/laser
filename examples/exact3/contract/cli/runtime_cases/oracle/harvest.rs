#![allow(dead_code, unused_imports)]
use serde_json::json;

fn record(value: serde_json::Value) {
    use std::io::Write;
    let file = std::env::var("TRACE").unwrap();
    let mut out = std::fs::OpenOptions::new().append(true).create(true).open(file).unwrap();
    writeln!(out, "{}", json!([std::thread::current().name().unwrap(), value])).unwrap();
}

#[path = "support/core_runner.rs"]
mod exact_runner;
mod behavior;
mod calls;
mod fns;
mod function_graph;
mod conditional_attribute_selection;
mod duo_lab;
mod capture;
mod store;

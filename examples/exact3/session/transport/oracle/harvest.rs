// The fixture files and stock Client are path modules. Keep the public
// request/response functions intact and observe the typed boundary.
extern crate exact_session as upstream;
extern crate self as exact_session;
pub use upstream::*;

include!("pick.rs");
#[path = "../../src/client.rs"]
pub mod client;

pub mod api {
    pub use crate::upstream::api::*;
    use serde_json::json;
    use std::{
        io::{self, BufReader, Write},
        os::{fd::AsRawFd, unix::net::UnixStream},
    };

    fn emit(value: serde_json::Value) {
        let Some(dir) = std::env::var_os("SES_CAPTURE") else {
            return;
        };
        let thread = std::thread::current();
        let path = std::path::PathBuf::from(dir).join(format!("{:?}.jsonl", thread.id()));
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(f, "{}", json!([thread.name(), value])).unwrap();
    }
    pub fn send(to: &mut UnixStream, record: &Request) -> io::Result<()> {
        let sent = crate::upstream::api::send(to, record);
        emit(json!([
            "send",
            to.as_raw_fd(),
            record.seq,
            op_tag(&record.op),
            sent.is_err()
        ]));
        sent
    }
    pub fn receive(from: &mut BufReader<UnixStream>) -> io::Result<Option<Reply>> {
        let reply: io::Result<Option<Reply>> = crate::upstream::api::receive(from);
        match &reply {
            Ok(Some(r)) => emit(json!([
                "receive",
                r.seq,
                r.checkpoint,
                r.result.as_ref().map(answer_tag).ok(),
                r.result.as_ref().err().map(|e| e.code as u32)
            ])),
            _ => emit(json!(["closed"])),
        }
        reply
    }
    include!("tags.rs");
}

#[path = "../../tests/descriptors.rs"]
mod descriptors;
#[path = "../../tests/engine_client.rs"]
mod engine_client;
#[path = "../../tests/isolation.rs"]
mod isolation;
#[path = "../../tests/leases.rs"]
mod leases;
#[path = "../../tests/lifecycle.rs"]
mod lifecycle;

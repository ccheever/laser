use exact_engine_api::*;
use exact_engine_worker::*;
use std::sync::mpsc::{self, channel, Receiver};
use std::time::Duration;

include!("probe.inc");

fn probe() -> Probe {
    let (log, rx) = channel();
    Probe {
        log,
        _log_rx: Some(rx),
        entered: channel().0,
        release: channel().1,
        slow: false,
        retry_due: false,
        queued: None,
        revisions: channel().1,
        _local: std::rc::Rc::new(()),
    }
}

fn main() {
    for arg in std::env::args().skip(1) {
        let capacity: usize = arg.parse().unwrap();
        let result = Worker::start(capacity, probe, || {});
        match result {
            Ok(w) => {
                w.stop_and_join();
                println!("{capacity}\tok");
            }
            Err(e) => println!("{capacity}\t{:?}\t{e}", e.kind()),
        }
    }
}

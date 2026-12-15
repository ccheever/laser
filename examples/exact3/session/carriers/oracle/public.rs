// This example links the complete unmodified package. Retain public
// observations, including the error text after unsuccessful startup.
use exact_engine_api::{Call, CapabilityInfo, Reply};
use exact_session::{CarrierChannel, CarrierStarts};
use std::{
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};

fn main() {
    let mut channel = CarrierChannel::waking(
        Box::new(|| Command::new("/definitely/no/session-carrier")),
        CarrierStarts::default(),
    );
    let wakes = Arc::new(AtomicUsize::new(0));
    let seen = wakes.clone();
    println!("owner {}", channel.session_owned());
    channel.set_wake(Some(Arc::new(move || {
        seen.fetch_add(1, Ordering::Relaxed);
    })));
    for op in [2, 2, 1, 2, 0, 3, 2, 2, 0, 2] {
        match op {
            0 => channel.begin_pump(true),
            1 => channel.begin_pump(false),
            2 => channel.arm(true),
            _ => channel.arm(false),
        }
        println!(
            "wake {op} {} {}",
            channel.session_owned(),
            wakes.load(Ordering::Relaxed)
        );
    }
    channel.set_wake(None);
    for ticket in [1u64, 2, 0, u64::MAX] {
        let capability: CapabilityInfo = serde_json::from_value(serde_json::json!({
            "session":1,"generation":1,"owner":0,"ticket":ticket,"kind":"OneShot"
        }))
        .unwrap();
        let call = Call {
            capability,
            target: "message".into(),
            source: format!("source{ticket}"),
            args: vec![],
        };
        let deliveries = channel.ask(call);
        let [(info, Reply::Called(Err(why)))] = deliveries.as_slice() else {
            panic!("missing startup failure")
        };
        println!("failed {} {:?} {}", info.ticket, why.kind, why.message);
        channel.cancel(ticket);
        println!(
            "pending {} deliveries {}",
            channel.is_pending(),
            channel.receive(Duration::ZERO).len()
        );
        channel.retire();
    }
}

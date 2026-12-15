// Compare the public API of the reference and the adapter on the same
// growing host. The separate ABI trace checks the number of attempts.
use exact_pkg_background::{native::NativeBackgroundHost, SyncRegistration, TaskConstraints};
use std::time::Instant;

fn main() {
    let mut host = NativeBackgroundHost::new(1, 1, Default::default());
    let start = Instant::now();
    for i in 0..1500 {
        let reg = SyncRegistration {
            task_id: format!("task-{i:04}"),
            min_interval_ms: 15000,
            constraints: TaskConstraints {
                unmetered: false,
                charging: false,
                discretionary: false,
            },
        };
        host.register_sync("acct", reg).unwrap();
    }
    eprintln!("registration time in ns {}", start.elapsed().as_nanos());
    let ids = host.active_task_ids();
    assert_eq!(ids.len(), 1500);
    println!("{}", serde_json::to_string(&ids).unwrap());
}

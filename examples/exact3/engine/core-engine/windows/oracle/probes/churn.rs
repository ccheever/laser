use exact_core_engine::ExactApp;
use std::sync::{Arc, Mutex};
fn main() {
    let app = ExactApp::new(exact_plan::builder::PlanBuilder::new(0, 0).plan().clone());
    let mut rng = 0x123456789abcdefu64;
    let mut rand = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    let targets = [
        None,
        Some("".to_string()),
        Some("é".to_string()),
        Some("e\u{301}".to_string()),
        Some("a\0b".to_string()),
        Some("🏳".repeat(16384)),
        Some("a".repeat(65535)),
    ];
    for i in 0..20000 {
        let slot = rand() % 205;
        let sid = match slot % 7 {
            0 => u64::MAX - slot,
            1 => slot << 32,
            2 => (slot << 54) | slot,
            _ => slot,
        };
        let target = &targets[(rand() % targets.len() as u64) as usize];
        let job = rand() % 16;
        match job {
            0..=4 => {
                let v = calls.clone();
                let h = app.register_window(sid, target.clone(), move || {
                    v.lock().unwrap().push((sid, i))
                });
                handles.push(h);
            }
            5..=7 => app.unregister_window(sid),
            8..=10 => app.update_window_target(sid, target.clone()),
            11 => app.set_app_scheme(sid, rand() as u8),
            12 => {
                app.broadcast_fence(sid, target.clone().unwrap_or_default());
            }
            13 if !handles.is_empty() => handles[rand() as usize % handles.len()].close(),
            _ => (),
        }
        let mut log = calls.lock().unwrap();
        println!(
            "{i} {job} {} {:?} {} {} {} {:?}",
            app.window_count(),
            app.find_window_by_target(target.as_deref().unwrap_or("")),
            app.app_scheme(),
            app.auth_epoch(),
            app.fence_snapshot().1.len(),
            *log
        );
        log.clear();
    }
    println!(
        "{:?}",
        handles.iter().map(|h| h.is_closed()).collect::<Vec<_>>()
    );
}

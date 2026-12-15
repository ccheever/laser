// Test-only instrumentation in a copy of the core workspace. Label slots
// by Rust type name, allowing the observer to preserve independent worlds
// across restores, moves and temporary proof simulations.
impl Scratches {
    fn trace(&mut self, args: std::fmt::Arguments<'_>) {
        use std::io::Write;
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(1);
        if self.trace_id == 0 {
            self.trace_id = NEXT.fetch_add(1, Ordering::Relaxed);
        }
        let name = std::thread::current().name().unwrap().to_string();
        let path = std::path::Path::new(&std::env::var("GC_SCRATCH_LOG").unwrap())
            .join(format!("{name}.txt"));
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
                 "{} {}", self.trace_id, args).unwrap();
    }
}

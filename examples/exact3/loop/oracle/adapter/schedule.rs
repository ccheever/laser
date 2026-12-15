use crate::units::Unit;

#[allow(dead_code, unused_imports)]
mod port {
    include!("admission.rs");
}
use port::ffi;
include!("constants.rs");
include!("pack.rs");

// Observation only. The driver checks that the original tests crossed the ABI.
fn completed(name: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("LOOP_LOG") {
        let line = format!(
            "{}\t{name}\n",
            std::thread::current().name().unwrap_or("<worker>")
        );
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        f.write_all(line.as_bytes()).unwrap();
    }
}

fn defaults() -> [u64; 9] {
    let mut row = [0; 9];
    assert_eq!(ffi::lo_schedule_defaults(&mut row).unwrap(), 9);
    completed("defaults");
    row
}

pub(crate) fn default_simulators() -> usize {
    defaults()[4] as usize
}

pub(crate) fn default_browsers() -> usize {
    defaults()[5] as usize
}

impl From<[u64; 9]> for Pools {
    fn from(row: [u64; 9]) -> Self {
        Self {
            simulator: row[4] as usize,
            browser: row[5] as usize,
            early_target: row[6] as usize,
        }
    }
}

impl Default for Pools {
    fn default() -> Self {
        defaults().into()
    }
}

impl Default for Job {
    fn default() -> Self {
        let row = defaults();
        assert_eq!(&row[7..], &[0, 0]);
        Self {
            #[cfg(test)]
            command: String::new(),
            seconds: f64::from_bits(row[0]),
            quiet: row[1] != 0,
            publishes: row[2] != 0,
            simulator_slots: row[3] as usize,
            pools: row.into(),
            exclusive: vec![],
            reads: vec![],
            after: vec![],
        }
    }
}

impl Pools {
    pub(super) fn limit(&self, resource: &str) -> Option<usize> {
        let mut value = [0];
        let known = ffi::lo_schedule_limit(
            self.simulator as u64,
            self.browser as u64,
            self.early_target as u64,
            resource.as_bytes(),
            &mut value,
        )
        .unwrap();
        completed("limit");
        known.then_some(value[0] as usize)
    }
}

impl Job {
    pub(super) fn reserved_simulator_slots(&self) -> Option<usize> {
        let p = Packet::jobs(std::slice::from_ref(self));
        let mut value = [0];
        let known = ffi::lo_schedule_reserved(&p.words, &p.names, p.text.as_bytes(), 0, &mut value)
            .unwrap();
        completed("reserved");
        known.then_some(value[0] as usize)
    }

    pub(super) fn slots(&self, resource: &str) -> usize {
        let n = ffi::lo_schedule_slots(self.simulator_slots as u64, resource.as_bytes()).unwrap();
        completed("slots");
        n as usize
    }
}

pub(super) fn publisher_dependencies<'a>(
    rows: impl Iterator<Item = Option<&'a Unit>> + Clone,
) -> Vec<Vec<usize>> {
    let p = Packet::publications(rows);
    let mut edges = vec![0; p.names.len()];
    let result =
        ffi::lo_schedule_dependencies(&p.words, &p.names, p.text.as_bytes(), &mut edges).unwrap();
    completed("dependencies");
    assert_eq!(result >> 32, 0, "no entry found for key");
    assert_eq!(result as usize, edges.len());
    p.words
        .chunks_exact(2)
        .map(|row| {
            let start = (row[1] >> 32) as usize;
            let count = row[1] as u32 as usize;
            edges[start..start + count]
                .iter()
                .map(|&x| x as usize)
                .collect()
        })
        .collect()
}

#[cfg(test)]
pub(super) fn next(jobs: &[Job], pending: &[usize], active: &[usize]) -> Option<usize> {
    next_counted(jobs, pending, active, false, || true)
}

pub(super) fn next_counted(
    jobs: &[Job],
    pending: &[usize],
    active: &[usize],
    extra: bool,
    mut visit: impl FnMut() -> bool,
) -> Option<usize> {
    let p = Packet::jobs(jobs);
    let active = ids(active);
    let pending = ids(pending);
    let checked = cfg!(debug_assertions);
    let extra = checked && extra;
    let mut progress = [0; 3];
    let scan = |credit, output: &mut [u64]| {
        let index = ffi::lo_schedule_next(
            &p.words,
            &p.names,
            p.text.as_bytes(),
            &pending,
            &active,
            credit,
            extra,
            checked,
            output,
        )
        .unwrap();
        completed("next");
        index
    };
    // Visit has no input. Replay a refused prefix to obtain its exact K status.
    let mut chosen = scan(u64::MAX, &mut progress);
    for credit in 0..progress[0] {
        if !visit() {
            chosen = scan(credit, &mut progress);
            break;
        }
    }
    if progress[2] == 2 {
        panic!("attempt to add with overflow");
    }
    (chosen != u32::MAX).then_some(chosen as usize)
}

#[cfg(test)]
#[path = "schedule_tests.rs"]
pub(crate) mod checks;

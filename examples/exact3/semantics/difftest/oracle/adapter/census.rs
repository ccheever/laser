#[cfg(test)]
use crate::refusal_class;
use crate::{dt_columns::lines as flatten, dt_ffi};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const CLASSES: [&str; 7] = [
    "unclassified",
    "world",
    "limit",
    "cycle",
    "value",
    "app",
    "type",
];
#[derive(Default)]
pub(crate) struct Census {
    pub(crate) classes: BTreeMap<&'static str, usize>,
    pub(crate) committed: BTreeSet<String>,
    pub(crate) attempted: BTreeSet<String>,
    pub(crate) tasks: BTreeSet<String>,
    pub(crate) steps: usize,
    pub(crate) multiple: usize,
    pub(crate) omitted: usize,
    totals: [u64; 12],
    data: Vec<u8>,
    keys: Vec<u32>,
}

pub(crate) struct Finding {
    pub class: &'static str,
    pub at: usize,
    pub line: String,
    pub reason: String,
}

impl Census {
    pub fn observe(&mut self, lines: &[String]) -> Vec<Finding> {
        let (text, ends) = flatten(lines);
        let size = |kind| {
            dt_ffi::dt_census_capacity(
                &self.totals,
                text.len().try_into().unwrap(),
                lines.len().try_into().unwrap(),
                kind,
            )
            .unwrap()
            .try_into()
            .unwrap()
        };
        let mut findings = vec![0; size(2)];
        self.data.resize(size(0), 0);
        self.keys.resize(size(1), 0);
        let n = dt_ffi::dt_census_observe(
            &text,
            &ends,
            &mut self.totals,
            &mut self.data,
            &mut self.keys,
            &mut findings,
        )
        .unwrap();
        assert!(n >= 0);
        // Only projections for Rust callers. No map feeds the next observation.
        [self.steps, self.multiple, self.omitted] = [
            self.totals[7] as usize,
            self.totals[8] as usize,
            self.totals[9] as usize,
        ];
        self.classes = CLASSES
            .into_iter()
            .zip(self.totals)
            .filter_map(|(k, n)| (n != 0).then_some((k, n as usize)))
            .collect();
        let names = std::str::from_utf8(&self.data[..self.totals[11] as usize]).unwrap();
        let set = |mask: u32| {
            self.keys[..3 * self.totals[10] as usize]
                .chunks_exact(3)
                .filter(|r| r[2] & mask != 0)
                .map(|r| names[r[0] as usize..(r[0] + r[1]) as usize].to_owned())
                .collect()
        };
        self.attempted = set(1);
        self.committed = set(2);
        self.tasks = set(4);
        findings[..n as usize * 5]
            .chunks_exact(5)
            .map(|r| Finding {
                class: CLASSES[r[0] as usize],
                at: r[1] as usize,
                line: lines[r[2] as usize].clone(),
                reason: String::from_utf8(text[r[3] as usize..(r[3] + r[4]) as usize].to_vec())
                    .unwrap(),
            })
            .collect()
    }
    pub fn passed(&self) -> bool {
        dt_ffi::dt_census_passed(&self.totals).unwrap()
    }
}

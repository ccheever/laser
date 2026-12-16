#[cfg(exact_core_no_std)]
use crate::no_std_prelude::Vec;

// Initialized ABI storage. K owns the live prefix, reserve policy, row
// initialization and all writes, including re-use after a pooled frame.
pub(crate) struct Targets {
    table: k::FxTargetTable,
    rows: Vec<k::FxTarget>,
}

impl Default for Targets {
    fn default() -> Self {
        Self {
            table: k::fx_targets_new().unwrap(),
            rows: Vec::new(),
        }
    }
}

impl Targets {
    pub fn clear(&mut self) {
        self.table = k::fx_targets_new().unwrap();
    }

    pub fn capacity(&self) -> usize {
        self.rows.len()
    }

    pub fn reserve(&mut self, extra: usize) {
        let n = k::fx_targets_need(
            self.table,
            self.capacity().try_into().unwrap(),
            extra.try_into().unwrap(),
        )
        .unwrap();
        self.rows.resize(n as usize, k::FxTarget::default());
    }

    pub fn append(&mut self, words: &[u32], through: u64) {
        self.reserve(1);
        k::fx_targets_append(
            &mut self.table,
            &mut self.rows,
            words[0] as i32,
            words[1] as i32,
            words[2] as i32,
            words[3],
            words[4],
            through,
        )
        .unwrap();
    }

    pub fn row(&self, index: usize) -> k::FxTarget {
        k::fx_targets_at(self, index.try_into().unwrap()).unwrap()
    }

    pub fn set_min(&mut self, index: usize, low: i32) {
        k::fx_targets_min(self, index.try_into().unwrap(), low).unwrap();
    }
}

impl core::ops::Deref for Targets {
    type Target = [k::FxTarget];
    fn deref(&self) -> &Self::Target {
        &self.rows[..self.table.used as usize]
    }
}

impl core::ops::DerefMut for Targets {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.rows[..self.table.used as usize]
    }
}

impl Resolution {
    // Private unit tests construct the original Target and inspect .size.
    #[cfg(test)]
    pub fn step(&mut self, items: &mut [Target]) -> bool {
        let mut rows: Vec<_> = items.iter().map(Target::row).collect();
        let done = self.try_step(&mut rows).unwrap();
        for (t, row) in items.iter_mut().zip(rows) {
            t.size = U::from_raw(row.size);
            t.through = f64::from_bits(row.through);
            t.sign = row.sign;
            t.frozen = row.frozen;
        }
        done
    }

    pub fn try_step(&mut self, items: &mut [k::FxTarget]) -> Result<bool, LayoutRefusal> {
        let mut progress = k::FxProgress::default();
        match k::fx_run(&mut self.0, items, 1, &mut progress)
            .map_err(|_| LayoutRefusal::UnsupportedSpace)?
        {
            1 => Ok(false),
            2 => Ok(true),
            3 => Err(LayoutRefusal::InvalidLength(UnitDiagnostic::Saturated)),
            _ => Err(LayoutRefusal::UnsupportedSpace),
        }
    }
}

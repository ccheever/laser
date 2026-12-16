// Host witnesses for one store borrow. K chooses the term and whether its
// fallback is needed. Only the original table can supply a Rust reference.
use exact_game_store::{Column, Store};

pub struct ColumnRoots<'store> {
    store: &'store Store,
    columns: &'store [Column],
    via: Option<&'store Column>,
}

impl<'store> ColumnRoots<'store> {
    // Bind before taking the hold, while the store permits table access.
    pub fn bind(store: &'store Store, via: Option<&'store Column>) -> Option<Self> {
        let columns = store.columns();
        if let Some(column) = via {
            if !columns.iter().any(|c| std::ptr::eq(c, column)) {
                return None;
            }
        }
        Some(Self {
            store,
            columns,
            via,
        })
    }

    pub fn via(&self) -> Option<&Column> {
        self.via
    }

    // The low word is gs_probe's continuation. Terminal results and stale
    // slots have no associated column. Keep the returned loan on this root.
    pub fn probe(&self, step: u64) -> Option<&Column> {
        let request = step as u32;
        if request == u32::MAX || request & 3 < 2 {
            return None;
        }
        let slot = (step >> 32) as usize;
        let primary = self.columns.get(slot)?;
        if request & 3 == 3 {
            self.columns.get(self.store.fallback(slot)?)
        } else {
            Some(primary)
        }
    }
}

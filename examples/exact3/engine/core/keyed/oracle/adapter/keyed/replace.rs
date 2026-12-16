use super::*;
use alloc::collections::BTreeMap;

fn text_key(fields: &[Scalar], key: usize) -> Option<&str> {
    match fields.get(key) {
        Some(Scalar::Utf8(s)) => Some(s.as_str()),
        _ => None,
    }
}

impl Turn<'_> {
    /// Reconcile a complete snapshot of string-keyed rows at one mounted parent.
    pub fn replace_keyed(
        &mut self,
        parent: SlotId,
        mut rows: Vec<Vec<Scalar>>,
    ) -> Result<(), CoreFault> {
        let compare = |held: &[Scalar], wanted: &Vec<Scalar>, key| {
            (text_key(held, key)? == text_key(wanted, key)?).then(|| held == wanted.as_slice())
        };
        if self.update_matching(parent, &mut rows, compare, core::mem::take)? {
            return Ok(());
        }
        self.replace_order(parent, rows)
    }

    /// Compare each pair once. A different key (None) needs order reconciliation.
    /// Delay taking fields until every key agrees so the fallback sees all rows.
    pub(super) fn update_matching<T>(
        &mut self,
        parent: SlotId,
        rows: &mut [T],
        compare: impl Fn(&[Scalar], &T, usize) -> Option<bool>,
        take: impl Fn(&mut T) -> Vec<Scalar>,
    ) -> Result<bool, CoreFault> {
        let current = self.collection(parent).ok_or(CoreFault::InvalidPlan)?;
        if current.order().len() as usize != rows.len() {
            return Ok(false);
        }
        let mut changed = Vec::new();
        for (index, (id, wanted)) in current.iter().zip(rows.iter()).enumerate() {
            let held = current.row(id).ok_or(CoreFault::StaleBase)?.fields();
            // Two keys per pair, then the fields of each matching pair.
            self.table_work().count(|c| c.keys_compared += 2);
            let Some(equal) = compare(held, wanted, current.schema.key_field) else {
                return Ok(false);
            };
            self.table_work().count(|c| c.keys_compared += 1);
            if !equal {
                changed.try_reserve(1)?;
                changed.push((index, id));
            }
        }
        if !changed.is_empty() {
            let mut edits = Vec::new();
            edits.try_reserve_exact(changed.len())?;
            for (index, id) in changed {
                let fields = take(&mut rows[index]);
                edits.push(KeyedEdit::Update { id, fields });
            }
            let base = current.base();
            self.apply_keyed(KeyedReceipt { base, edits })?;
        }
        Ok(true)
    }

    pub(super) fn replace_order(
        &mut self,
        parent: SlotId,
        rows: Vec<Vec<Scalar>>,
    ) -> Result<(), CoreFault> {
        // Adapter: Rust numbers the string keys as met; K pairs each wanted
        // row with a held one (keyed/receipt.lsrk `core_keyed_replace`).
        let current = self.collection(parent).ok_or(CoreFault::InvalidPlan)?;
        let key = current.schema.key_field;
        let mut ids = BTreeMap::<&str, u64>::new();
        let mut held = Vec::new();
        let mut held_keys = Vec::new();
        for id in current.iter() {
            let fields = current.row(id).ok_or(CoreFault::StaleBase)?.fields();
            let k = text_key(fields, key).ok_or(CoreFault::TypeMismatch)?;
            let next = ids.len() as u64;
            held_keys.push(*ids.entry(k).or_insert(next));
            held.push((id, fields));
        }
        let mut wanted_keys = Vec::with_capacity(rows.len());
        for row in &rows {
            let Some(k) = text_key(row, key) else {
                // Each current row's key is read once and each wanted row's twice.
                let read = held.len() + 2 * rows.len();
                self.table_work().count(|c| c.keys_compared += read as u64);
                return Err(CoreFault::TypeMismatch);
            };
            let next = ids.len() as u64;
            wanted_keys.push(*ids.entry(k).or_insert(next));
        }
        let keys = ids.len() as u32;
        let (n, m) = (held.len() as u32, rows.len() as u32);
        let mut work =
            alloc::vec![0u64; core_k::core_keyed_replace_words(n, m, keys).unwrap() as usize];
        let mut made = alloc::vec![0u64; 3 * (held.len() + 2 * rows.len())];
        let mut res = [0u64; 2];
        let code = core_k::core_keyed_replace(
            &held_keys,
            &wanted_keys,
            keys,
            &mut work,
            &mut made,
            &mut res,
        )
        .unwrap();
        assert_eq!(code, 0, "K reconciliation status");
        self.table_work().count(|c| c.keys_compared += res[1]);
        let mut rows: Vec<Option<Vec<Scalar>>> = rows.into_iter().map(Some).collect();
        let mut edits = Vec::new();
        for edit in made[..3 * res[0] as usize].chunks(3) {
            let (a, b) = (edit[1] as usize, edit[2] as usize);
            match edit[0] {
                1 => {
                    let at = u32::try_from(b).map_err(|_| CoreFault::IntegerOverflow)?;
                    let fields = rows[a].take().unwrap();
                    edits.push(KeyedEdit::Insert { at, fields });
                }
                3 => edits.push(KeyedEdit::Delete(held[a].0)),
                4 => {
                    let dest_after_removal =
                        u32::try_from(b).map_err(|_| CoreFault::IntegerOverflow)?;
                    edits.push(KeyedEdit::Move {
                        id: held[a].0,
                        dest_after_removal,
                    });
                }
                6 => {
                    let row = rows[b].take().unwrap();
                    if held[a].1 != row.as_slice() {
                        edits.push(KeyedEdit::Update {
                            id: held[a].0,
                            fields: row,
                        });
                    }
                }
                k => panic!("K reconciliation edit {k}"),
            }
        }
        if edits.is_empty() {
            return Ok(());
        }
        let base = current.base();
        self.apply_keyed(KeyedReceipt { base, edits })
    }
}

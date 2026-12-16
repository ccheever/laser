// Harness stand-in for the placement loan. The edge, sweep and trace drivers
// compile the adapter inside the stock grid sources, whose Placement keeps
// Rust maps, and they feed coverage deltas that no placement produces. The
// adapter reads coverage only through covered_line, so these drivers answer
// it from their own map. The integrated build lends the K placement owner.
use alloc::collections::BTreeMap;

pub struct Placement<'a>(pub Option<&'a BTreeMap<i64, i64>>);

impl Placement<'_> {
    pub(crate) fn covered_line(&self, _axis: usize, line: i64) -> Option<i64> {
        self.0.and_then(|m| m.get(&line)).copied()
    }
}

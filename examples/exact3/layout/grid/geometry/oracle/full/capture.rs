use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io::Write,
    sync::{LazyLock, Mutex},
};
static SEEN: LazyLock<Mutex<BTreeMap<Vec<u32>, Vec<u32>>>> = LazyLock::new(Default::default);
pub fn record(src: &[u32], dst: &[u32]) {
    let mut seen = SEEN.lock().unwrap();
    if let Some(previous) = seen.get(src) {
        assert_eq!(previous, dst);
        return;
    }
    seen.insert(src.to_vec(), dst.to_vec());
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("GD_TRACE").unwrap())
        .unwrap();
    let data: Vec<u8> = [
        crate::wire::word_count(src.len()),
        crate::wire::word_count(dst.len()),
    ]
    .iter()
    .chain(src)
    .chain(dst)
    .flat_map(|x| x.to_le_bytes())
    .collect();
    f.write_all(&data).unwrap();
}

use exact_layout::*;
// Record the style reads the original natural-height walk actually makes.
pub(crate) struct Visits<'a> {
    pub tree: &'a dyn LayoutTree,
    pub keys: std::cell::RefCell<Vec<NodeKey>>,
    pub unproven: bool,
}
impl LayoutTree for Visits<'_> {
    fn retire_slot(&mut self) -> bool {
        unreachable!()
    }
    fn has_unread_keywords(&self, k: NodeKey) -> bool {
        self.tree.has_unread_keywords(k)
    }
    fn contains(&self, k: NodeKey) -> bool {
        self.tree.contains(k)
    }
    fn check_subtree(&self, _: NodeKey) -> Result<(), LayoutRefusal> {
        unreachable!()
    }
    fn has_leaf_storage(&self) -> bool {
        unreachable!()
    }
    fn leaf_source(&self, k: NodeKey) -> Option<Option<&std::rc::Rc<dyn MeasureLeaf>>> {
        self.tree.leaf_source(k)
    }
    fn mutations(&mut self) -> Option<&mut dyn TreeMutations> {
        unreachable!()
    }
    fn children(&self, k: NodeKey) -> &[NodeKey] {
        self.tree.children(k)
    }
    fn parent(&self, k: NodeKey) -> Option<NodeKey> {
        self.tree.parent(k)
    }
    fn style(&self, k: NodeKey) -> &BoxStyle {
        self.keys.borrow_mut().push(k);
        self.tree.style(k)
    }
    fn has_measured_leaf(&self, k: NodeKey) -> bool {
        self.tree.has_measured_leaf(k)
    }
    fn text_style(&self, k: NodeKey) -> &TextStyle {
        self.tree.text_style(k)
    }
    fn text(&self, k: NodeKey) -> &str {
        self.tree.text(k)
    }
    fn text_source(&self, k: NodeKey) -> (&str, Option<TextVersion>, &TextSourceId) {
        self.tree.text_source(k)
    }
    fn paragraph_limit(&self, k: NodeKey) -> Option<core::num::NonZeroU32> {
        self.tree.paragraph_limit(k)
    }
    fn epoch(&self, k: NodeKey) -> Epoch {
        self.tree.epoch(k)
    }
    fn deps(&self, k: NodeKey) -> &SubtreeDeps {
        self.tree.deps(k)
    }
    fn hints(&self, k: NodeKey) -> SubtreeHints {
        if self.unproven {
            SubtreeHints::UNPROVEN
        } else {
            self.tree.hints(k)
        }
    }
    fn calc_table(&self) -> &CalcTable {
        self.tree.calc_table()
    }
}

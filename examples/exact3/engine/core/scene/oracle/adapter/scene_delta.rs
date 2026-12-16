//! Persistent radix directories for the immutable reader and the dirty suffix.
//! Slice 1 text nodes are siblings at the scene root, ordered by stable slot.
//! Adapter: the directories' pages, their sharing and release, rank and selection, the
//! pending delta's decisions and counts and the publication state are K's
//! (scene/radix.lsrk, scene/compose.lsrk); the rows stay in Rust's pools.
use crate::layout_seam::Extended;
use crate::splices::{
    coalesce_splices, ChildOrder, D2Splice, PendingSplices, SceneBase, SpliceEdit, TurnSplices,
};
use crate::{
    shared::{Handle, Pool},
    slot::{SlotId, SLOT_LIMIT},
    CoreFault,
};
#[cfg(debug_assertions)]
use alloc::rc::Rc;
use alloc::{string::String, vec::Vec};
#[cfg(debug_assertions)]
use core::cell::Cell;
use core::{cell::RefCell, fmt};

#[derive(Clone)]
pub struct Text(pub(crate) Handle<String>);
impl Text {
    pub fn try_string(&self) -> Result<String, CoreFault> {
        self.0.read(|s| owned_text(s))
    }
    pub fn with_str<R>(&self, read: impl FnOnce(&str) -> R) -> R {
        self.0.read(|s| read(s))
    }
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.0.read(|s| s.starts_with(prefix))
    }
    fn len(&self) -> usize {
        self.0.read(String::len)
    }
}
pub(crate) fn owned_text(s: &str) -> Result<String, CoreFault> {
    let mut text = String::new();
    text.try_reserve_exact(s.len())?;
    text.push_str(s);
    Ok(text)
}
impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.0.identical(&other.0) || self.0.read(|a| other.0.read(|b| a == b))
    }
}
impl Eq for Text {}
impl PartialEq<&str> for Text {
    fn eq(&self, other: &&str) -> bool {
        self.0.read(|s| s == *other)
    }
}
impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.try_string().map_err(|_| fmt::Error)?.fmt(f)
    }
}

#[path = "scene_delta_columns.rs"]
pub mod columns;
#[path = "scene_delta_properties.rs"]
mod properties;
pub use properties::{DisplayFields, Field, Operand, Properties, StringProperty};
pub(crate) use properties::{PropertyStorage, PropertyWrite};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextNode {
    /// Presentation generation of this mount, independent of slot quarantine.
    pub mount_generation: u32,
    /// Host node number assigned at mount time, deterministic across replay.
    pub number: u32,
    pub id: SlotId,
    pub text: Text,
    pub properties: Properties,
    pub layout: Option<crate::layout_seam::LayoutOutput>,
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct CoreCounters {
    pub window_row_visits: u64,
    pub arena_row_visits: u64,
    pub settlement_row_visits: u64,
    pub journal_replays: u64,
    pub directory_visits: u64,
    pub pages_prepared: u64,
    pub reader_row_reads: u64,
    pub delta_row_reads: u64,
    pub published_bytes: u64,
    pub wakes: u64,
}

#[path = "scene_delta_radix.rs"]
mod radix;
use radix::{status, Tree};
#[path = "scene_delta_wire.rs"]
mod wire;
#[derive(Clone, Default)]
pub struct ReaderProjection {
    pub(crate) epoch: u64,
    nodes: Tree<TextNode>,
    directed: Option<Tree<SlotId>>,
    orders: crate::directory::Directory<ChildOrder>,
    /// The border paint and scroll bounds of each node whose record has either.
    extended: crate::directory::Directory<Extended>,
    /// Reverse lookup from mount-time host number (> SLOT_LIMIT) to live SlotId.
    numbers: crate::directory::Directory<SlotId>,
}
pub enum TextQuery<'a> {
    Text,
    Field { mask: Option<&'a str> },
}

impl ReaderProjection {
    pub(crate) async fn drop_async(self) {
        self.nodes.drop_async().await;
        if let Some(directed) = self.directed {
            directed.drop_async().await;
        }
        self.orders
            .drop_with_async(async |order| order.drop_async().await)
            .await;
        self.extended.drop_async().await;
        self.numbers.drop_async().await;
    }
    #[cfg(debug_assertions)]
    pub(crate) fn reclaims(&self) -> u64 {
        self.nodes.pool.reclaims()
            + self.nodes.values.reclaims()
            + self
                .directed
                .as_ref()
                .map_or(0, |t| t.pool.reclaims() + t.values.reclaims())
    }
    pub fn child_order(&self, parent: SlotId) -> ChildOrder {
        self.orders.get(parent.bits()).cloned().unwrap_or_default()
    }
    fn directed(&self, id: SlotId) -> bool {
        self.directed.as_ref().and_then(|t| t.get(id.slot)) == Some(id)
    }
    pub(crate) fn set_directed(
        &mut self,
        id: SlotId,
        directed: bool,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        if directed != self.directed(id) {
            self.directed.get_or_insert_with(Default::default).set(
                id.slot,
                directed.then_some(id),
                #[cfg(debug_assertions)]
                counts,
            )?
        }
        Ok(())
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn len(&self) -> u32 {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn get(&self, id: SlotId) -> Option<TextNode> {
        self.nodes.get(id.slot).filter(|n| n.id == id)
    }
    /// The border paint and scroll bounds a node's record carries, where it has either.
    pub fn extended(&self, id: SlotId) -> Option<Extended> {
        self.extended.get(id.bits()).copied()
    }
    pub(crate) fn set_extended(&mut self, id: SlotId, value: Option<Extended>) {
        match value {
            Some(v) => self.extended.put(id.bits(), v),
            None if self.extended.get(id.bits()).is_some() => self.extended.remove(id.bits()),
            None => {}
        }
    }
    pub fn texts(
        &self,
        root: Option<SlotId>,
        mut include: impl FnMut(SlotId) -> bool,
    ) -> Result<Vec<String>, CoreFault> {
        self.shown_texts(root, |id| include(id).then_some(TextQuery::Text))
    }

    /// Read visible text and field values in display order. Secure fields supply
    /// their replacement string so their contents never leave the reader.
    pub fn shown_texts<'a>(
        &self,
        root: Option<SlotId>,
        mut role: impl FnMut(SlotId) -> Option<TextQuery<'a>>,
    ) -> Result<Vec<String>, CoreFault> {
        let mut texts = Vec::new();
        for mounted in self.preorder(root.as_slice()) {
            let (row, _) = mounted?;
            let text = match role(row.id) {
                Some(TextQuery::Text) => row.text.try_string()?,
                Some(TextQuery::Field { mask }) => {
                    let Some(value) = row.properties.string(StringProperty::Value) else {
                        continue;
                    };
                    match mask.filter(|_| value != "") {
                        Some(mask) => owned_text(mask)?,
                        None => value.try_string()?,
                    }
                }
                None => continue,
            };
            texts.push(text);
        }
        Ok(texts)
    }
    pub fn ancestor(
        &self,
        mut id: SlotId,
        mut accepts: impl FnMut(SlotId) -> bool,
    ) -> Option<SlotId> {
        loop {
            if accepts(id) {
                return Some(id);
            }
            id = self.get(id)?.layout?.parent?;
        }
    }
    /// Read each mounted node once, in displayed preorder.
    pub fn preorder(
        &self,
        roots: &[SlotId],
    ) -> impl Iterator<Item = Result<(TextNode, Vec<SlotId>), CoreFault>> + '_ {
        let mut pending: Vec<_> = roots.iter().rev().copied().collect();
        core::iter::from_fn(move || {
            let id = pending.pop()?;
            Some((|| {
                let row = self.get(id).ok_or(CoreFault::StaleSlot)?;
                let order = self.child_order(id);
                let children = (0..order.len())
                    .map(|i| order.get(i).ok_or(CoreFault::StaleBase))
                    .collect::<Result<Vec<_>, _>>()?;
                pending.extend(children.iter().rev().copied());
                Ok((row, children))
            })())
        })
    }
    pub fn current(&self, slot: u32) -> Option<SlotId> {
        self.nodes.get(slot).map(|n| n.id)
    }
    /// The host node number assigned to `id` at mount time.
    pub fn number(&self, id: SlotId) -> Option<u32> {
        if id.generation == 0 {
            return Some(id.slot + 1);
        }
        self.nodes
            .at(id.slot, |h| h.read(|n| (n.id == id).then_some(n.number)))
            .flatten()
    }
    /// Resolve a host node number to its live mounted slot, before or after publication.
    pub fn resolve(&self, number: u32) -> Option<SlotId> {
        let id = if number <= SLOT_LIMIT {
            SlotId {
                slot: number.checked_sub(1)?,
                generation: 0,
            }
        } else {
            *self.numbers.get(number.into())?
        };
        (self.current(id.slot) == Some(id)).then_some(id)
    }
    pub fn node_at(&self, index: u32) -> Option<TextNode> {
        self.nodes.select(index)
    }
    pub(crate) fn set(
        &mut self,
        slot: u32,
        node: Option<TextNode>,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<Option<Handle<TextNode>>, CoreFault> {
        if slot >= SLOT_LIMIT {
            return Err(CoreFault::OutOfBounds);
        }
        let old_number = self.nodes.at(slot, |h| h.read(|n| n.number));
        let new_entry = node.as_ref().map(|n| (n.number, n.id));
        let row = node.map(|n| self.nodes.values.put(n)).transpose()?;
        self.nodes.set_handle(
            slot,
            row.clone(),
            #[cfg(debug_assertions)]
            counts,
        )?;
        if let Some(old) = old_number.filter(|&n| n > SLOT_LIMIT) {
            if new_entry.map(|(n, _)| n) != Some(old) {
                self.numbers.remove(old.into());
            }
        }
        if let Some((num, id)) = new_entry.filter(|&(n, _)| n > SLOT_LIMIT) {
            if old_number != Some(num) {
                self.numbers.put(num.into(), id);
            }
        }
        Ok(row)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeEdit {
    Created(TextNode),
    Updated(TextNode),
    Removed(SlotId),
}
impl NodeEdit {
    fn id(&self) -> SlotId {
        match self {
            Self::Created(n) | Self::Updated(n) => n.id,
            Self::Removed(id) => *id,
        }
    }
}
#[derive(Clone)]
enum StoredEdit {
    Created(Handle<TextNode>),
    Updated(Handle<TextNode>),
    Removed(SlotId),
}
impl StoredEdit {
    fn id(&self) -> SlotId {
        match self {
            Self::Created(n) | Self::Updated(n) => n.read(|n| n.id),
            Self::Removed(id) => *id,
        }
    }
    fn unpack(self) -> NodeEdit {
        match self {
            Self::Created(n) => NodeEdit::Created(n.read(Clone::clone)),
            Self::Updated(n) => NodeEdit::Updated(n.read(Clone::clone)),
            Self::Removed(id) => NodeEdit::Removed(id),
        }
    }
    /// K's edit kind: 1 created, 2 updated, 3 removed.
    fn kind(&self) -> u32 {
        match self {
            Self::Created(_) => 1,
            Self::Updated(_) => 2,
            Self::Removed(_) => 3,
        }
    }
    /// The text, properties and layout a created or updated row encodes.
    fn size(&self) -> u64 {
        match self {
            Self::Created(n) | Self::Updated(n) => n.read(payload),
            Self::Removed(_) => 0,
        }
    }
}
fn payload(n: &TextNode) -> u64 {
    (n.text.len() + n.properties.bytes() + n.layout.map_or(0, |l| l.wire_size())) as u64
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildSplice {
    pub index: u32,
    pub remove_count: u32,
    pub inserted: Option<SlotId>,
}
pub(crate) struct SpliceBatch {
    pub base: SceneBase,
    pub parent: SlotId,
    pub edits: Vec<SpliceEdit>,
}
#[derive(Clone)]
struct EditRecord {
    /// Retained only while this update can still compose with a later turn.
    /// Freezing releases it before the revision leaves the session.
    original: RefCell<Option<Handle<TextNode>>>,
    edit: StoredEdit,
    directed: bool,
    promoted: bool,
    /// Which of a border, scroll bounds and typography follow the record's layout, and in
    /// [`EditRecord::ORIGINAL`] whether the row the pending delta began from had any.
    extended: u8,
}
impl EditRecord {
    const ORIGINAL: u8 = 0x80;
    fn bytes(&self) -> u64 {
        core_k::core_scene_record_bytes(
            self.edit.kind(),
            self.edit.size(),
            u64::from(self.extended),
            self.directed,
            self.promoted,
        )
        .unwrap()
    }
}
#[derive(Clone, Default)]
pub(crate) struct Pending {
    /// K's counts: updates in place, the XOR of their slots (naming the remaining
    /// original when only one stands) and the bytes the delta encodes to.
    k: [u64; 3],
    edits: Tree<EditRecord>,
    children: Option<Tree<PendingSplices>>,
}
impl Pending {
    pub(crate) async fn drop_async(self) {
        self.edits.drop_async().await;
        if let Some(children) = self.children {
            children
                .drop_with_async(async |p| p.drop_async().await)
                .await;
        }
    }
    pub fn any(&self) -> bool {
        self.edits.len() != 0 || self.children.as_ref().is_some_and(|t| t.len() != 0)
    }
    pub fn empty_like(&self) -> Self {
        Self {
            k: [0; 3],
            edits: self.edits.empty_like(),
            children: self.children.as_ref().map(Tree::empty_like),
        }
    }
    pub fn splice(
        &mut self,
        batch: &SpliceBatch,
        reader: &mut ReaderProjection,
        epoch: u64,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        self.splice_edits(
            batch.base,
            batch.parent,
            &batch.edits,
            reader,
            epoch,
            #[cfg(debug_assertions)]
            counts,
        )
    }
    pub(crate) fn splice_edits(
        &mut self,
        base: SceneBase,
        parent: SlotId,
        edits: &[SpliceEdit],
        reader: &mut ReaderProjection,
        epoch: u64,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        let children = self.children.get_or_insert_with(Default::default);
        let old = children.get(parent.slot);
        let mut p = old
            .clone()
            .unwrap_or_else(|| PendingSplices::new(base, parent, reader.child_order(parent)));
        // Acknowledging a flight changes the named base, but the suffix already
        // references precisely that order. Other parents may have advanced the epoch.
        p.base = base;
        let next = coalesce_splices(
            &p,
            TurnSplices {
                base,
                parent,
                head: epoch,
                anchors: &[],
                edits,
            },
        )?;
        let bytes = next.encoded_len();
        let old_bytes = old.map_or(0, |p| p.encoded_len());
        status(core_k::core_scene_resize(&mut self.k, old_bytes as u64, bytes as u64).unwrap())?;
        if next.order().is_empty() {
            reader.orders.remove(parent.bits())
        } else {
            reader.orders.put(parent.bits(), next.order().clone())
        }
        children.set(
            parent.slot,
            (bytes != 0).then_some(next),
            #[cfg(debug_assertions)]
            counts,
        )
    }
    pub fn compose(
        &mut self,
        base: &ReaderProjection,
        id: SlotId,
        new: Option<Handle<TextNode>>,
        extended: Option<Extended>,
        directed: bool,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        let previous = self.edits.get(id.slot);
        let was = previous.as_ref().map_or(0, |r| r.edit.kind());
        let original = match &previous {
            Some(r) => r.original.borrow().clone(),
            None => base.nodes.at(id.slot, Clone::clone),
        };
        let base_extended = match &previous {
            Some(_) => None,
            None => base.extended(id),
        };
        let old = original
            .as_ref()
            .map(|row| base.nodes.read_row(row))
            .filter(|node| node.id == id);
        let base_directed = previous.is_none() && base.directed(id);
        let mut facts = 0u64;
        facts |= u64::from(old.is_some());
        facts |= u64::from(new.is_some()) << 1;
        if let (Some(old), Some(new)) = (&old, &new) {
            facts |= u64::from(new.read(|n| n != old)) << 2;
        }
        facts |= u64::from(base_extended.is_some()) << 3;
        facts |= u64::from(base_extended == extended) << 4;
        facts |= u64::from(extended.is_some()) << 5;
        facts |= u64::from(base_directed) << 6;
        facts |= u64::from(
            old.as_ref()
                .is_some_and(|n| n.layout.is_some_and(|l| l.parent.is_some())),
        ) << 7;
        facts |= u64::from(directed) << 8;
        facts |= u64::from(new.as_ref().is_some_and(|n| n.read(|n| n.layout.is_some()))) << 9;
        let size = new.as_ref().map_or(0, |n| n.read(payload));
        let mut res = [0u64; 7];
        status(
            core_k::core_scene_compose(
                &self.k,
                was,
                previous.as_ref().map_or(0, |r| u64::from(r.extended)),
                previous.as_ref().map_or(0, EditRecord::bytes),
                facts,
                size,
                extended.map_or(0, |e| u64::from(e.bits())),
                &mut res,
            )
            .unwrap(),
        )?;
        let kind = res[0] as u32;
        let edit = match kind {
            1 => Some(StoredEdit::Created(new.expect("K creates a new row"))),
            2 => Some(StoredEdit::Updated(new.expect("K updates to a new row"))),
            3 => Some(StoredEdit::Removed(old.expect("K removes an old row").id)),
            _ => None,
        };
        let edit = edit.map(|edit| EditRecord {
            original: RefCell::new(original.filter(|_| res[4] != 0)),
            edit,
            directed: res[1] != 0,
            promoted: res[2] != 0,
            extended: res[3] as u8,
        });
        self.edits.set(
            id.slot,
            edit,
            #[cfg(debug_assertions)]
            counts,
        )?;
        status(core_k::core_scene_composed(&mut self.k, id.slot, was, kind, res[6]).unwrap())
    }
}

/// What [`crate::CoreSession::pending_change`] reads of the pending delta.
#[derive(Default)]
pub struct PendingChange {
    pub updated: Vec<TextNode>,
    pub created: Vec<SlotId>,
    pub removed: Vec<SlotId>,
    pub parents: Vec<SlotId>,
}

/// Each record and its root-child splice apply in ascending slot order.
#[derive(Clone)]
pub struct SceneDelta {
    pending: Pending,
    head: ReaderProjection,
    /// Its bytes leave out each border.
    #[cfg(test)]
    pub(crate) unwritten_border: bool,
}
impl SceneDelta {
    pub fn records(&self) -> impl Iterator<Item = (NodeEdit, Option<ChildSplice>)> + '_ {
        (0..self.pending.edits.len()).filter_map(|i| {
            let EditRecord {
                edit,
                directed,
                promoted,
                ..
            } = self.pending.edits.select(i)?;
            let edit = edit.unpack();
            let id = edit.id();
            let splice = match edit {
                _ if directed => None,
                NodeEdit::Updated(_) if !promoted => None,
                _ => Some(ChildSplice {
                    index: self.head.nodes.rank(id.slot)
                        - self.head.directed.as_ref().map_or(0, |t| t.rank(id.slot)),
                    remove_count: u32::from(matches!(edit, NodeEdit::Removed(_))),
                    inserted: (promoted || matches!(edit, NodeEdit::Created(_))).then_some(id),
                }),
            };
            Some((edit, splice))
        })
    }
    /// The border and scroll bounds this revision froze for a node of its records, which its
    /// bytes encode whatever the session has done since.
    pub fn record_extended(&self, id: SlotId) -> Option<Extended> {
        self.head.extended(id)
    }
    pub fn child_splices(&self) -> impl Iterator<Item = D2Splice> + '_ {
        self.pending
            .children
            .iter()
            .flat_map(|t| (0..t.len()).flat_map(|i| t.select(i).unwrap().records()))
    }
}
pub struct PublishedRevision {
    pub base: u64,
    pub epoch: u64,
    pub delta: SceneDelta,
}
#[derive(Default)]
pub(crate) struct Scene {
    pub reader: ReaderProjection,
    /// K's state: the acknowledged epoch, whether one is in flight, and which.
    k: [u64; 3],
    pub pending: Pending,
}
impl Scene {
    #[cfg(debug_assertions)]
    pub fn counters(&self, mut counters: CoreCounters) -> CoreCounters {
        counters.reader_row_reads = self.reader.nodes.row_reads.get()
            + self
                .reader
                .directed
                .as_ref()
                .map_or(0, |t| t.row_reads.get());
        counters.delta_row_reads = self.pending.edits.row_reads.get()
            + self
                .pending
                .children
                .as_ref()
                .map_or(0, |t| t.row_reads.get());
        counters
    }
    pub fn splice_base(&self) -> SceneBase {
        let mut base = [0u64; 3];
        assert!(core_k::core_scene_base(&self.k, &mut base).unwrap());
        SceneBase {
            acknowledged: base[0],
            frozen: (base[1] != 0).then_some(base[2]),
            head: self.reader.epoch,
        }
    }
    pub fn visible(&self, id: SlotId) -> bool {
        // A removed published slot cannot be live again until its removal is acknowledged.
        match self.pending.edits.get(id.slot) {
            Some(r) => r.edit.id() == id && !matches!(r.edit, StoredEdit::Created(_)),
            None => self.reader.get(id).is_some(),
        }
    }
    pub fn take(
        &mut self,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Option<PublishedRevision> {
        let mut base = [0u64; 1];
        if !core_k::core_scene_take(&mut self.k, self.reader.epoch, self.pending.any(), &mut base).unwrap() {
            return None;
        }
        let empty = self.pending.empty_like();
        let mut pending = core::mem::replace(&mut self.pending, empty);
        let mut slot = [0u64; 1];
        match core_k::core_scene_release_originals(&mut pending.k, &mut slot).unwrap() {
            0 => (),
            1 => {
                pending.edits.at(slot[0] as u32, |row| {
                    row.read(|r| drop(r.original.take()))
                });
            }
            _ => pending.edits.each(|row| row.read(|r| drop(r.original.take()))),
        }
        #[cfg(debug_assertions)]
        {
            counts.published_bytes += pending.k[2];
        }
        #[cfg(debug_assertions)]
        {
            counts.wakes += 1;
        }
        Some(PublishedRevision {
            base: base[0],
            epoch: self.reader.epoch,
            delta: SceneDelta {
                pending,
                head: self.reader.clone(),
                #[cfg(test)]
                unwritten_border: false,
            },
        })
    }
    pub fn ack(&mut self, epoch: u64) -> Result<(), CoreFault> {
        status(core_k::core_scene_ack(&mut self.k, epoch).unwrap())
    }
}

impl crate::CoreSession {
    /// Give back what a bulk revision grew the pending delta's pools of records and pages
    /// to, once the revision is taken and its records released. Only a session whose plan
    /// mounts rows after boot publishes such a revision, and only its product calls this.
    pub fn release_records(&mut self) {
        let pending = &self.scene.pending;
        (
            pending.edits.values.give_back(),
            pending.edits.pool.give_back(),
        );
        if let Some(children) = &pending.children {
            (children.values.give_back(), children.pool.give_back());
        }
    }
    /// Whether the next delta can be taken without waiting for a receipt.
    pub fn has_revision(&self) -> bool {
        core_k::core_scene_has_revision(&self.scene.k, self.scene.pending.any()).unwrap()
    }

    /// The nodes the pending delta updates in place, each read once, or `None` when it
    /// creates, removes or moves a node, which only a walk of the head can publish.
    pub fn pending_updates(&self) -> Option<alloc::vec::Vec<TextNode>> {
        let pending = &self.scene.pending;
        if pending.children.as_ref().is_some_and(|t| t.len() != 0) {
            return None;
        }
        let mut updates = alloc::vec::Vec::new();
        for i in 0..pending.edits.len() {
            match pending.edits.select(i)? {
                EditRecord {
                    edit: StoredEdit::Updated(node),
                    promoted: false,
                    ..
                } => updates.push(node.read(Clone::clone)),
                _ => return None,
            }
        }
        Some(updates)
    }
    /// The pending delta's records, each read once: the nodes it updates, creates and
    /// removes, and the parents whose child order it changes, each alive in the head.
    /// `None` when a node joins or leaves the root list, or loses its parent and stays,
    /// which only a walk of the head can publish.
    pub fn pending_change(&self) -> Option<PendingChange> {
        let pending = &self.scene.pending;
        let mut change = PendingChange::default();
        for i in 0..pending.edits.len() {
            let EditRecord {
                edit,
                directed,
                promoted,
                ..
            } = pending.edits.select(i)?;
            match edit {
                _ if promoted => return None,
                StoredEdit::Updated(node) => change.updated.push(node.read(Clone::clone)),
                StoredEdit::Created(node) if directed => change.created.push(node.read(|n| n.id)),
                StoredEdit::Removed(id) if directed => change.removed.push(id),
                StoredEdit::Created(_) | StoredEdit::Removed(_) => return None,
            }
        }
        let created = |id: SlotId| {
            let edit = pending.edits.get(id.slot);
            matches!(
                edit,
                Some(EditRecord {
                    edit: StoredEdit::Created(_),
                    ..
                })
            )
        };
        for t in pending.children.iter() {
            for i in 0..t.len() {
                let parent = t.select(i)?.parent();
                if self.scene.reader.get(parent).is_some() && !created(parent) {
                    change.parents.push(parent);
                }
            }
        }
        Some(change)
    }
    /// Abandon an external publisher's frozen epoch and reserve the current head for
    /// a whole publication. The acknowledged epoch and slot quarantine still apply.
    /// Use this only when the host will receive the whole head, bypassing the delta.
    pub fn republish_whole(&mut self, refused: u64) -> Result<u64, CoreFault> {
        self.freeze_reader(Some(refused))
    }
    /// Freeze the reader for an external scene, including a visit-only publication.
    pub fn freeze_reader(&mut self, previous: Option<u64>) -> Result<u64, CoreFault> {
        let scene = &mut self.scene;
        status(
            core_k::core_scene_freeze(
                &mut scene.k,
                previous.is_some(),
                previous.unwrap_or(0),
                scene.reader.epoch,
            )
            .unwrap(),
        )?;
        scene.pending = scene.pending.empty_like();
        Ok(scene.reader.epoch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn originals_belong_only_to_unpublished_updates() {
        let mut session = crate::CoreSession::new(1);
        let (a, b) = session
            .turn(|t| Ok((t.create_text("a")?, t.create_text("b")?)))
            .unwrap();
        let first = session.take_revision().unwrap();
        session.acknowledge(first.epoch).unwrap();
        session
            .turn(|t| {
                t.set_text(a, "one")?;
                t.set_text(b, "two")
            })
            .unwrap();
        session.turn(|t| t.set_text(a, "a")).unwrap();
        let pending = &session.scene.pending;
        let holds = |p: &Pending, id: SlotId| {
            p.edits
                .get(id.slot)
                .is_some_and(|r| r.original.into_inner().is_some())
        };
        assert!(!holds(pending, a));
        assert!(holds(pending, b));
        let update = session.take_revision().unwrap();
        assert!(!holds(&update.delta.pending, b));
        assert!(!holds(&session.scene.pending, b));
        assert_eq!(update.delta.records().count(), 1);
    }

    /// Removing the last node asks the directory's pool for no page, though the frame
    /// shown still holds every page the node is under: with every slot of the pool in use
    /// and its next page refused, the removal commits an empty scene, the frame shown
    /// reads as it did, and the refusal still stands for the next page asked for. A core
    /// that copies a shared page before it knows the removal empties it is refused here.
    #[test]
    fn removing_the_last_node_asks_for_no_page() {
        let mut session = crate::CoreSession::new(1);
        let a = session.turn(|t| t.create_text("a")).unwrap();
        let first = session.take_revision().unwrap();
        session.acknowledge(first.epoch).unwrap();
        let shown = session.reader();
        let pool = session.scene.reader.nodes.pool.clone();
        let mut held = alloc::vec::Vec::new();
        pool.refuse_page();
        while let Ok(page) = pool.put() {
            held.push(page);
        }
        pool.refuse_page();
        assert_eq!(session.turn(|t| t.remove(a)), Ok(()));
        assert_eq!(session.reader().nodes.len(), 0);
        assert!(session.reader().get(a).is_none());
        assert_eq!(shown.nodes.len(), 1);
        assert!(shown.get(a).is_some());
        assert_eq!(pool.put().err(), Some(CoreFault::AllocationRefused));
        // A removal that leaves a row copies the shared pages it changes, as any write.
        let (b, c) = session
            .turn(|t| Ok((t.create_text("b")?, t.create_text("c")?)))
            .unwrap();
        let both = session.reader();
        session.turn(|t| t.remove(b)).unwrap();
        assert_eq!(session.reader().nodes.len(), 1);
        assert!(session.reader().get(c).is_some() && session.reader().get(b).is_none());
        assert!(both.get(b).is_some() && both.get(c).is_some());
        // Removing what no page holds changes nothing and asks for nothing.
        let mut tree = Tree::<u32>::default();
        #[cfg(debug_assertions)]
        let mut counts = CoreCounters::default();
        tree.pool.refuse_page();
        let removed = tree.set(
            7,
            None,
            #[cfg(debug_assertions)]
            &mut counts,
        );
        assert_eq!((removed, tree.len()), (Ok(()), 0));
        assert_eq!(tree.pool.allocated_slots(), 0);
    }
}

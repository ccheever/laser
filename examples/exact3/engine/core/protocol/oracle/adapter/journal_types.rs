/// K's record of one inverse (shared/journal.lsrk): tag, key (two words),
/// image and the mark it displaced (three words).
type KRecord = [u32; 7];
/// The published tags (shared/journal.lsrk).
#[allow(dead_code)]
mod k_tags {
    pub const TICKET: u32 = 0;
    pub const KEYED: u32 = 1;
    pub const BINDING: u32 = 2;
    pub const DEMAND: u32 = 3;
    pub const LAYOUT: u32 = 4;
    pub const LAYOUT_PAGE: u32 = 5;
    pub const BODY: u32 = 6;
    pub const NAMED: u32 = 7;
    pub const INSETS: u32 = 8;
    pub const ENV: u32 = 9;
    pub const FONT: u32 = 10;
    pub const READER: u32 = 11;
    pub const STYLE: u32 = 12;
    pub const HEADS: u32 = 13;
    pub const META_PAGE: u32 = 14;
    pub const META: u32 = 15;
    pub const NODE_PAGE: u32 = 16;
    pub const NODE: u32 = 17;
    pub const LAYOUT_K: u32 = 18;
}
/// What a record's words do not hold: the typed preimage its writer keeps.
enum Image {
    None,
    Ticket(crate::door::TicketPreimage),
    Keyed(crate::keyed::Collections),
    Binding(Vec<CellId>),
    Body(crate::style_ir::BodyFont),
    Insets([i32; 4]),
    LayoutEnv(Box<crate::layout_seam::LayoutEnv>),
    Style(Option<crate::layout_seam::Shared>),
    Heads(Heads),
    Meta(Meta),
    Node(Option<(u32, (Text, crate::scene_delta::Properties))>),
}
const NO_MARK: TouchStamp = TouchStamp {
    turn: DedupStamp(0),
    watermark: 0,
};
impl TouchStamp {
    /// A stamp in the log's three words: turn low, turn high, watermark.
    fn k3(self) -> [u32; 3] {
        [
            self.turn.0 as u32,
            (self.turn.0 >> 32) as u32,
            self.watermark as u32,
        ]
    }
    fn from_k3(w: [u32; 3]) -> Self {
        Self {
            turn: DedupStamp(u64::from(w[0]) | u64::from(w[1]) << 32),
            watermark: w[2] as usize,
        }
    }
}
/// An inverse as K's tag, key, image word and carried mark, beside the
/// preimage its writer keeps.
fn split(undo: Undo) -> (u32, u64, u32, TouchStamp, Image) {
    use k_tags as t;
    match undo {
        Undo::Ticket(old) => (t::TICKET, 0, 0, NO_MARK, Image::Ticket(old)),
        Undo::Keyed(old, previous) => (t::KEYED, 0, 0, previous, Image::Keyed(old)),
        Undo::Binding(key, entry) => (t::BINDING, key, 0, NO_MARK, Image::Binding(entry)),
        Undo::Demand(id, previous) => (t::DEMAND, id.0 as u64, 0, previous, Image::None),
        Undo::Layout(slot, previous) => (t::LAYOUT, u64::from(slot), 0, previous, Image::None),
        Undo::LayoutPage(slot) => (t::LAYOUT_PAGE, u64::from(slot), 0, NO_MARK, Image::None),
        Undo::Body(old) => (t::BODY, 0, 0, NO_MARK, Image::Body(old)),
        Undo::Named(slot) => (t::NAMED, u64::from(slot), 0, NO_MARK, Image::None),
        Undo::Insets(old) => (t::INSETS, 0, 0, NO_MARK, Image::Insets(old)),
        Undo::LayoutEnv(old) => (t::ENV, 0, 0, NO_MARK, Image::LayoutEnv(old)),
        Undo::FontViewport(old) => {
            let key = u64::from(old[0].to_bits()) | u64::from(old[1].to_bits()) << 32;
            (t::FONT, key, 0, NO_MARK, Image::None)
        }
        Undo::InsetReader(id, before, after) => {
            let key = u64::from(id.slot) | u64::from(id.generation) << 32;
            let image = u32::from(before) | u32::from(after) << 8;
            (t::READER, key, image, NO_MARK, Image::None)
        }
        Undo::Style(at, replaced) => (t::STYLE, u64::from(at), 0, NO_MARK, Image::Style(replaced)),
        Undo::Heads(old, previous) => (t::HEADS, 0, 0, previous, Image::Heads(old)),
        Undo::MetaPage(slot) => (t::META_PAGE, u64::from(slot), 0, NO_MARK, Image::None),
        Undo::Meta(slot, old, previous) => (t::META, u64::from(slot), 0, previous, Image::Meta(old)),
        Undo::NodePage(slot) => (t::NODE_PAGE, u64::from(slot), 0, NO_MARK, Image::None),
        Undo::Node(slot, old, previous) => (t::NODE, u64::from(slot), 0, previous, Image::Node(old)),
    }
}
/// The inverse a K tag names over its record's words and preimage. A tag
/// that does not match its preimage is a broken log.
fn rebuild(tag: u32, k: &KRecord, image: Image) -> Result<Undo, CoreFault> {
    use k_tags as t;
    let key = u64::from(k[1]) | u64::from(k[2]) << 32;
    let slot = k[1];
    let previous = TouchStamp::from_k3([k[4], k[5], k[6]]);
    Ok(match (tag, image) {
        (t::TICKET, Image::Ticket(old)) => Undo::Ticket(old),
        (t::KEYED, Image::Keyed(old)) => Undo::Keyed(old, previous),
        (t::BINDING, Image::Binding(entry)) => Undo::Binding(key, entry),
        (t::DEMAND, Image::None) => Undo::Demand(CellId(key as usize), previous),
        (t::LAYOUT, Image::None) => Undo::Layout(slot, previous),
        (t::LAYOUT_PAGE, Image::None) => Undo::LayoutPage(slot),
        (t::BODY, Image::Body(old)) => Undo::Body(old),
        (t::NAMED, Image::None) => Undo::Named(slot),
        (t::INSETS, Image::Insets(old)) => Undo::Insets(old),
        (t::ENV, Image::LayoutEnv(old)) => Undo::LayoutEnv(old),
        (t::FONT, Image::None) => Undo::FontViewport([f32::from_bits(k[1]), f32::from_bits(k[2])]),
        (t::READER, Image::None) => Undo::InsetReader(
            SlotId {
                slot,
                generation: k[2],
            },
            k[3] as u8,
            (k[3] >> 8) as u8,
        ),
        (t::STYLE, Image::Style(replaced)) => Undo::Style(slot as u8, replaced),
        (t::HEADS, Image::Heads(old)) => Undo::Heads(old, previous),
        (t::META_PAGE, Image::None) => Undo::MetaPage(slot),
        (t::META, Image::Meta(old)) => Undo::Meta(slot, old, previous),
        (t::NODE_PAGE, Image::None) => Undo::NodePage(slot),
        (t::NODE, Image::Node(old)) => Undo::Node(slot, old, previous),
        _ => return Err(CoreFault::InvalidPlan),
    })
}
#[derive(Default)]
pub struct TxnJournal {
    /// K's records, newest last; each writer's preimage at the same index in
    /// `images`. Two lists keep each element's size, and so `trim`'s kept
    /// capacity, no larger than the Rust log's.
    records: Vec<KRecord>,
    images: Vec<Image>,
    cells: Vec<CellState>,
    /// Each layout row a turn first touches, and whether it stood before the turn. The
    /// rows that stood are kept apart, in the same order: a row the turn mounts has no
    /// preimage and takes none's room.
    layout_rows: Vec<(SlotId, bool)>,
    layout_preimages: Paged<(u32, LayoutRow), 4>,
    layout_marks: Pages<TouchStamp>,
    /// K's journal words: the stamp, the heads mark and the keyed mark.
    k: [u32; 9],
    meta_marks: Pages<TouchStamp>,
    node_marks: Pages<TouchStamp>,
}

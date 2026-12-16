use super::*;
use crate::wire::codec::{Reader, Writer};
use laser_style as k;

// The ABI has one u32 extent. Reject oversized text before the
// generated binding could turn an overflowing length into a trap.
pub(super) fn input_len(len: usize) -> Option<u32> {
    u32::try_from(len).ok()
}

pub(super) fn input(s: &str) -> Option<&[u8]> {
    input_len(s.len())?;
    Some(s.as_bytes())
}

pub(super) fn grow(length: usize) -> usize {
    let next = length.saturating_mul(2).min(u32::MAX as usize);
    assert!(length < next, "calculation exceeds one K slice");
    next
}

fn tag(n: &Node) -> u64 {
    match n {
        Node::Value(_, u) => {
            (match u {
                Unit::Number => 0,
                Unit::Percent => 1,
                Unit::Px => 2,
                Unit::Viewport(v) => 3 + *v as u64,
                Unit::Container(v) => 13 + *v as u64,
                Unit::Rem => 128,
            }) * 256
        }
        Node::Env(t) => {
            1 + 256
                * match t {
                    EnvTerm::Inset(e) => *e as u64,
                    EnvTerm::Local(e) => 4 + *e as u64,
                    EnvTerm::Segment(v, x, y) => {
                        8 + *v as u64 + 256 * (*x as u64) + 65536 * (*y as u64)
                    }
                    EnvTerm::Region(r, e) => 16 + (*r as u64) * 4 + *e as u64,
                    EnvTerm::TitleBar(v) => 36 + *v as u64,
                    EnvTerm::LocalRegion(r, e) => 40 + (*r as u64) * 4 + *e as u64,
                    EnvTerm::KeyboardBottom => 60,
                }
        }
        Node::Sum(c) => 2 + 256 * c.len() as u64,
        Node::Product(c) => 3 + 256 * c.len() as u64,
        Node::Negate(_) => 4,
        Node::Invert(_) => 5,
        Node::Min(c) => 6 + 256 * c.len() as u64,
        Node::Max(c) => 7 + 256 * c.len() as u64,
        Node::Clamp(c) => {
            8 + (0..3)
                .map(|i| u64::from(c[i].is_some()) << (8 + i))
                .sum::<u64>()
        }
    }
}

fn rect(r: &env::Rect) -> [u32; 4] {
    [r.x, r.y, r.width, r.height].map(f32::to_bits)
}

// The host lends the backing for one immutable K pool. Only the
// public node() borrow needs a stable Rust view of those words.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Held {
    node: Node,
    pub(super) data: Box<[u64]>,
    first: usize,
    pub(super) flags: u32,
}
impl Held {
    pub(super) fn new(node: Node) -> Self {
        let pairs = flattened(&node);
        let mut data = vec![0; pairs.len() + 2].into_boxed_slice();
        let view = k::ks_calc_hold(&pairs, &mut data).unwrap();
        assert_ne!(view, 0);
        Self {
            node,
            data,
            first: (view >> 32) as usize,
            flags: view as u32,
        }
    }

    pub(super) fn node(&self) -> &Node {
        &self.node
    }
    pub(super) fn words(&self) -> &[u64] {
        &self.data[self.first..]
    }
}

// Only rows addressable by the two u8 grid dimensions cross the ABI.
// A public Env may carry surplus segments after the last grid cell.
pub(super) fn segment_count(env: &Env) -> usize {
    env.segments
        .len()
        .min(usize::from(env.cols) * usize::from(env.rows))
}

pub(super) fn fields(env: &Env, mask: u32, read_local: bool) -> Vec<u32> {
    if mask & 16 == 0 {
        return vec![];
    }
    let mut fields = vec![0; 36];
    fields[..4].copy_from_slice(&[env.top, env.right, env.bottom, env.left].map(f32::to_bits));
    fields[4] = env.cols.into();
    fields[5] = env.rows.into();
    for (i, e) in Edge::ALL.into_iter().enumerate() {
        if read_local && mask & (256 << i) != 0 {
            fields[8 + i] = env.local_inset(e).to_bits();
        }
    }
    if let Some(regions) = env.regions {
        fields[6] = 1;
        for (i, v) in regions.into_iter().flatten().enumerate() {
            fields[12 + i] = v.to_bits();
        }
    }
    if let Some(r) = env.titlebar_area {
        fields[7] = 1;
        fields[32..].copy_from_slice(&rect(&r));
    }
    for r in &env.segments[..segment_count(env)] {
        fields.extend(rect(r));
    }
    fields
}

pub(crate) fn flattened(n: &Node) -> Vec<u64> {
    fn append(n: &Node, v: &mut Vec<u64>) {
        v.push(tag(n));
        v.push(if let Node::Value(x, _) = n {
            x.to_bits()
        } else {
            0
        });
        for child in n.children() {
            append(child, v)
        }
    }
    let mut v = vec![];
    append(n, &mut v);
    v
}

pub(super) fn undefined(n: &Held, env: &Env) -> bool {
    let source = fields(env, n.flags, false);
    k::ks_calc_sample(n.words(), &source, &mut vec![0; n.words().len()]).unwrap() != 1
}

// Status two leaves the missing-operand bit in the result. The cell
// evaluator needs that marker as well as the defined environment leaves.
pub(crate) fn cell_tree(n: &Node, env: &Env) -> Vec<u64> {
    let tree = flattened(n);
    let source = fields(env, k::ks_calc_dependencies(&tree).unwrap(), true);
    let mut dst = vec![0; tree.len()];
    let status = k::ks_calc_sample(&tree, &source, &mut dst).unwrap();
    assert_ne!(status, 0);
    dst
}

pub(super) fn convert(row: StyleId, text: String) -> Option<Dimension> {
    let value = match k::ks_calc_request(input(&text)?, row as u32, true, &mut [0; 3]).unwrap() {
        1 => crate::StyleValue::Text(text.into()),
        3 => crate::StyleValue::Auto,
        _ => return None,
    };
    let mut props = crate::StyleProps::default();
    props.set_dynamic(row, &value).ok()?;
    let result = props.get(row);
    let tag = match result {
        crate::RowValue::Dimension(_) => 28,
        _ => u32::MAX,
    };
    if !k::ks_calc_response(
        row as u32,
        tag,
        u32::try_from(props.relative.iter().count()).ok()?,
    )
    .unwrap()
    {
        return None;
    }
    if let crate::RowValue::Dimension(d) = result {
        Some(d)
    } else {
        None
    }
}

pub(super) fn value(n: &Node, env: &Env, basis: Option<f64>) -> Option<f64> {
    let words = flattened(n);
    project(&words, k::ks_calc_dependencies(&words).unwrap(), env, basis)
}

pub(super) fn context(env: &Env, basis: Option<f64>) -> [u64; 5] {
    let xy = |x: f32, y: f32| x.to_bits() as u64 | ((y.to_bits() as u64) << 32);
    [
        u64::from(basis.is_some())
            + 2 * u64::from(env.screen.is_some())
            + 4 * u64::from(cfg!(target_arch = "aarch64"))
            + 8 * u64::from(env::linked()),
        basis.unwrap_or_default().to_bits(),
        xy(env.viewport_width, env.viewport_height),
        env.screen.map_or(0, |(x, y)| xy(x, y)),
        env.root_font_size.to_bits() as u64,
    ]
}

pub(super) fn project(tree: &[u64], mask: u32, env: &Env, basis: Option<f64>) -> Option<f64> {
    let ctx = context(env, basis);
    let mut stack = vec![0; tree.len() / 2];
    k::ks_calc_execute(
        tree,
        &ctx,
        &fields(env, mask, true),
        &mut vec![0; tree.len()],
        &mut stack,
    )
    .unwrap()
    .then(|| f64::from_bits(stack[0]))
}

pub(super) fn simplify(n: &Node) -> Node {
    reduce(&flattened(n))
}
fn reduce(tree: &[u64]) -> Node {
    let mut capacity = 4 + 4 * tree.len();
    loop {
        let mut dst = vec![0; capacity / 2];
        let count = k::ks_calc_simplify(&tree, &mut vec![0; capacity], &mut dst).unwrap();
        if count == u32::MAX {
            capacity = grow(capacity);
            continue;
        }
        let mut it = dst[..count as usize * 2].chunks_exact(2);
        let value = unpack(&mut it);
        assert_eq!(it.len(), 0);
        return value;
    }
}

pub(super) fn limits(n: &Node) -> bool {
    let tree = flattened(n);
    k::ks_calc_limits(&tree, &mut vec![0; tree.len() / 2]).unwrap()
}

pub(super) fn encode(entry: &Entry, w: &mut Writer) {
    let mut bytes = vec![];
    let len = match entry {
        Entry::Tree(n) => {
            let tree = n.words();
            bytes.resize(10 * (tree.len() / 2), 0);
            k::ks_calc_write(&tree, &mut vec![0; tree.len() / 2 + 1], &mut bytes).unwrap()
        }
        Entry::Text { text, .. } => {
            bytes.resize(5 + text.len(), 0);
            k::ks_calc_write_text(text.as_bytes(), &mut bytes).unwrap()
        }
    };
    assert_ne!(len, 0);
    w.bytes(&bytes[..len as usize])
}

pub(super) fn unpack(it: &mut std::slice::ChunksExact<'_, u64>) -> Node {
    let p = it.next().unwrap();
    let code = p[0] as u32;
    let field = (code >> 8) as u8;
    let list =
        |it: &mut std::slice::ChunksExact<'_, u64>| (0..(code >> 8)).map(|_| unpack(it)).collect();
    match code & 255 {
        0 => Node::Value(
            f64::from_bits(p[1]),
            match field {
                0 => Unit::Number,
                1 => Unit::Percent,
                2 => Unit::Px,
                128 => Unit::Rem,
                13..=18 => Unit::Container(ContainerUnit::ALL[field as usize - 13]),
                _ => Unit::Viewport(ViewportUnit::ALL[field as usize - 3]),
            },
        ),
        1 => Node::Env(match field {
            0..=3 => EnvTerm::Inset(Edge::from_index(field).unwrap()),
            4..=7 => EnvTerm::Local(Edge::from_index(field - 4).unwrap()),
            8..=13 => EnvTerm::Segment(
                SegmentVar::from_index(field - 8).unwrap(),
                (code >> 16) as u8,
                (code >> 24) as u8,
            ),
            16..=35 => EnvTerm::Region(
                Region::from_index((field - 16) / 4).unwrap(),
                Edge::from_index(field % 4).unwrap(),
            ),
            40..=59 => EnvTerm::LocalRegion(
                Region::from_index((field - 40) / 4).unwrap(),
                Edge::from_index(field % 4).unwrap(),
            ),
            60 => EnvTerm::KeyboardBottom,
            _ => EnvTerm::TitleBar(TitleBarVar::from_index(field - 36).unwrap()),
        }),
        2 => Node::Sum(list(it)),
        3 => Node::Product(list(it)),
        4 => Node::Negate(Box::new(unpack(it))),
        5 => Node::Invert(Box::new(unpack(it))),
        6 => Node::Min(list(it)),
        7 => Node::Max(list(it)),
        8 => Node::Clamp(Box::new(std::array::from_fn(|i| {
            (field & (1 << i) != 0).then(|| unpack(it))
        }))),
        _ => unreachable!(),
    }
}

pub(super) fn scan(r: &mut Reader<'_>) -> Option<Node> {
    let s = r
        .clone()
        .bytes(r.remaining().min(wire::MAX_NODES * 10))
        .unwrap();
    let mut tree = vec![0; s.len().min(wire::MAX_NODES) * 2];
    let result = k::ks_calc_read(s, &mut tree).unwrap();
    r.bytes(result as u32 as usize).unwrap();
    let len = (result >> 32) as usize;
    if len == 0 {
        return None;
    }
    let mut it = tree[..2 * len].chunks_exact(2);
    let n = unpack(&mut it);
    assert_eq!(it.len(), 0);
    Some(n)
}

pub(super) fn css(n: &Node, out: &mut String) {
    print_words(&flattened(n), out)
}
pub(super) fn print_words(tree: &[u64], out: &mut String) {
    let mut frames = vec![0; tree.len() / 2 + 1];
    let mut bytes = vec![0; 128];
    let mut count = k::ks_comparison_css(&tree, &mut frames, &mut bytes).unwrap() as usize;
    if count > bytes.len() {
        bytes.resize(count, 0);
        count = k::ks_comparison_css(&tree, &mut frames, &mut bytes).unwrap() as usize;
    }
    assert!(count > 0);
    out.push_str(std::str::from_utf8(&bytes[..count]).unwrap());
}

pub(super) fn build(text: &str, mode: u32) -> Result<Vec<u64>, u32> {
    let source = input(text).ok_or(18u32)?;
    let mut capacity = 64;
    loop {
        let mut dst = vec![0; capacity];
        let result = k::ks_calc_build(
            source,
            mode,
            env::linked(),
            &mut vec![0; capacity],
            &mut vec![0; 4 * capacity + 4],
            &mut dst,
            &mut vec![0; capacity / 2],
        )
        .unwrap();
        if result == u32::MAX as u64 {
            capacity = grow(capacity);
            continue;
        }
        if result >> 32 == 0 {
            return Err(result as u32);
        }
        dst.truncate((result >> 32) as usize * 2);
        return Ok(dst);
    }
}

pub(super) fn parsed(text: &str, mode: u32) -> Result<Node, u32> {
    build(text, mode).map(|pairs| unpack(&mut pairs.chunks_exact(2)))
}

pub(super) fn compact(tree: Node) -> Dimension {
    let mut out = [0; 2];
    let tag = k::ks_calc_dimension(&flattened(&tree), &mut out).unwrap();
    let x = f32::from_bits(out[0]);
    let v = out[1] as usize;
    match tag {
        2 => Dimension::Points(x),
        3 => Dimension::Percent(x),
        4 => Dimension::Calc(x, f32::from_bits(out[1])),
        5 => Dimension::Env(Edge::ALL[v], x),
        6 => Dimension::Region(Region::ALL[(v - 16) / 4], Edge::ALL[v % 4], x),
        7 => Dimension::Segment(
            SegmentVar::ALL[(v & 255) - 8],
            (v >> 8) as u8,
            (v >> 16) as u8,
            x,
        ),
        8 => Dimension::Viewport(ViewportUnit::ALL[v], x),
        9 => Dimension::Compare(Comparison::intern(tree)),
        _ => unreachable!(),
    }
}
pub(super) fn flags(n: &Node) -> u32 {
    k::ks_calc_dependencies(&flattened(n)).unwrap()
}
pub(super) fn localized(n: &Held, env: &Env) -> Option<Dimension> {
    let mut tree = n.words().to_vec();
    let edges = n.flags >> 8;
    let points = Edge::ALL.map(|e| {
        if edges & (1 << e as u32) != 0 {
            env.local_inset(e).to_bits()
        } else {
            0
        }
    });
    k::ks_calc_localize(&mut tree, &points)
        .unwrap()
        .then(|| compact(reduce(&tree)))
}

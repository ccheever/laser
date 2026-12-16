use super::*;
use crate::wire::codec::{Reader, Writer};
use laser_style as k;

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

fn pair(n: &Node, env: Option<&Env>) -> [u64; 2] {
    let mut code = tag(n);
    let bits = match n {
        Node::Value(v, _) => v.to_bits(),
        Node::Env(t) if env.is_some() => match t.value(env.unwrap()) {
            Some(v) => v.to_bits(),
            None => {
                code |= 1 << 32;
                0
            }
        },
        _ => 0,
    };
    [code, bits]
}

pub(crate) fn flattened(n: &Node, env: Option<&Env>) -> Vec<u64> {
    fn append(n: &Node, env: Option<&Env>, v: &mut Vec<u64>) {
        v.extend(pair(n, env));
        for child in n.children() {
            append(child, env, v)
        }
    }
    let mut v = vec![];
    append(n, env, &mut v);
    v
}

pub(super) fn value(n: &Node, env: &Env, basis: Option<f64>) -> Option<f64> {
    project(0, n, env, basis)
}

pub(super) fn project(key: u64, n: &Node, env: &Env, basis: Option<f64>) -> Option<f64> {
    let xy = |x: f32, y: f32| x.to_bits() as u64 | ((y.to_bits() as u64) << 32);
    let ctx = [
        u64::from(basis.is_some()) + 2 * u64::from(env.screen.is_some()),
        basis.unwrap_or_default().to_bits(),
        xy(env.viewport_width, env.viewport_height),
        env.screen.map_or(0, |(x, y)| xy(x, y)),
        env.root_font_size.to_bits() as u64,
    ];
    let tree = flattened(n, Some(env));
    let mut stack = vec![0; tree.len() / 2];
    if key != 0 {
        return k::ks_calc_snapshot(key, &tree, &ctx, &mut vec![0; tree.len() + 2], &mut stack)
            .unwrap()
            .then(|| f64::from_bits(stack[0]));
    }
    k::ks_calc_value(&tree, &ctx, &mut stack)
        .unwrap()
        .then(|| f64::from_bits(stack[0]))
}

pub(super) fn simplify(n: &Node) -> Node {
    reduce(&flattened(n, None))
}
fn reduce(tree: &[u64]) -> Node {
    let mut capacity = 4 + 4 * tree.len();
    loop {
        let mut dst = vec![0; capacity / 2];
        let count = k::ks_calc_simplify(&tree, &mut vec![0; capacity], &mut dst).unwrap();
        if count == u32::MAX {
            capacity *= 2;
            continue;
        }
        let mut it = dst[..count as usize * 2].chunks_exact(2);
        let value = unpack(&mut it);
        assert_eq!(it.len(), 0);
        return value;
    }
}

pub(super) fn limits(n: &Node) -> bool {
    let tree = flattened(n, None);
    k::ks_calc_limits(&tree, &mut vec![0; tree.len() / 2]).unwrap()
}

pub(super) fn encode(entry: &Entry, w: &mut Writer) {
    let mut bytes = vec![];
    let len = match entry {
        Entry::Tree(n) => {
            let tree = flattened(n, None);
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

fn unpack(it: &mut std::slice::ChunksExact<'_, u64>) -> Node {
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
    let s = r.clone().bytes(r.remaining()).unwrap();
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
    let tree = flattened(n, None);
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

pub(super) fn parsed(text: &str, mode: u32, limited: bool) -> Result<Node, u32> {
    let mut tree = vec![0; 64];
    loop {
        let v = k::ks_calc_parse(text.as_bytes(), mode, limited, env::linked(), &mut tree).unwrap();
        if v == u32::MAX as u64 {
            tree.resize(tree.len() * 2, 0);
            continue;
        }
        if v >> 32 == 0 {
            return Err(v as u32);
        }
        return Ok(reduce(&tree[..(v >> 32) as usize * 2]));
    }
}

pub(super) fn compact(tree: Node) -> Dimension {
    let mut out = [0; 2];
    let tag = k::ks_calc_dimension(&flattened(&tree, None), &mut out).unwrap();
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
    k::ks_calc_dependencies(&flattened(n, None)).unwrap()
}
pub(super) fn localized(n: &Node, env: &Env) -> Option<Dimension> {
    let mut tree = flattened(n, None);
    let edges = flags(n) >> 8;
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

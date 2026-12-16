// Additional linked clients. Rust supplies both the theme read-filter
// bits and the borrowed rows used by layout, through the public API.
use exact_kernel_style::{
    style::{roles, theme},
    style_tree::{StyleOp, StyleTree},
    ColorValue, Direction, NodeType, StyleId, StyleProps, StyleValue,
};
use laser_style as k;

struct Rng(u64);
impl Rng {
    fn n(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % bound
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.n(items.len())]
    }
}

fn check_role(name: &str) -> bool {
    let id = roles::role(name).or_else(|| {
        if name.starts_with('-') {
            None
        } else {
            roles::role(&format!("-exact-{name}"))
        }
    });
    let mut dst = [0; 96];
    let answer = k::ks_theme_role_named(name.as_bytes(), &mut dst).unwrap();
    if let Some(id) = id {
        let role = roles::role_of(id).unwrap();
        let prefix = if roles::is_css_system(role) {
            ""
        } else {
            "-exact-"
        };
        let canonical = format!("{prefix}{}", role.name);
        assert_eq!(answer >> 32, u64::from(id), "{name:?}");
        assert_eq!(
            &dst[..answer as u32 as usize],
            canonical.as_bytes(),
            "{name:?}"
        );
        true
    } else {
        assert_eq!(answer, u64::MAX, "{name:?}");
        false
    }
}

fn colors(g: &mut Rng, counts: &mut [u32; 3]) {
    let tokens = [
        "brand",
        "CanvasText",
        "brand",
        "color-mix(in srgb,red,blue)",
        "ink",
    ];
    let values = [
        "#ffee00",
        "#0000",
        "light-dark(red, blue)",
        "AccentColorText",
        "-exact-label",
        "-exact-platform-color(web test, red)",
        "color(display-p3 1 0 0)",
        "color(--dci-p3 1 2 3)",
        "rgb(6, 7, 8)",
        "bad!",
        "brand",
        "blue",
    ];
    let mut pool = String::new();
    let mut rows = vec![];
    let mut entries = vec![];
    for (i, name) in tokens.iter().copied().enumerate() {
        let value = g.pick(&values);
        let kind = theme::Kind::of(if g.n(5) == 0 { 1 } else { 0 }).unwrap();
        let role = i == 1 || i == 3;
        entries.push((name, value, role, kind, false));
        let start = pool.len() as u32;
        pool.push_str(name);
        rows.extend([
            start,
            name.len() as u32,
            pool.len() as u32,
            value.len() as u32,
            kind as u32,
            u32::from(role),
        ]);
        pool.push_str(value);
    }
    let table = theme::kinded(entries);
    let _scope = theme::bind(&table);
    let mut context = k::KsThemeContext {
        thread: 32,
        table: 0,
        last: 1,
        top: 1,
    };
    let mut tmp = [0; 256];
    for i in 0..16 {
        let key = g.pick(&[
            "brand",
            "BRAND",
            " CanvasText ",
            "cANVASTEXT",
            "color-mix(in srgb,red,blue)",
            "color-mix(in srgb,red,BLUE)",
            "ink",
            " ink ",
            "no.such.color",
            "",
            "  #111 ",
            "-exact-system-red",
            "#000",
            "red",
            "blue",
        ]);
        theme::take_named();
        let rust = StyleValue::Text(key.into()).color_value(StyleId::TextColor);
        let bit = theme::take_named();
        let actual = k::ks_theme_color(
            &mut context,
            32,
            k::KsThemeTable {
                handle: 7,
                count: 5,
            },
            &rows,
            pool.as_bytes(),
            key.as_bytes(),
            &[],
            StyleId::TextColor.bit(),
            &mut tmp,
        )
        .unwrap();
        assert_eq!(
            (context.thread, context.table, context.top, context.last),
            (32, 0, 1, i + 2)
        );
        assert_eq!(actual.named, bit, "{key:?} {pool:?}");
        let (code, tag, bits) = match rust {
            Ok(ColorValue::Fixed(c)) => (0, 0, c.0 as u64),
            Ok(ColorValue::LightDark(a, b)) => (0, 1, u64::from(a.0) | (u64::from(b.0) << 32)),
            Ok(ColorValue::Role(id)) => (0, 2, id as u64),
            Ok(ColorValue::Platform(_)) => (0, 3, 0),
            Ok(ColorValue::Wide(_)) => (0, 4, 0),
            Ok(ColorValue::Profiled(_)) => {
                let ordinal = exact_color::PROFILES
                    .iter()
                    .position(|row| row.0 == "--dci-p3")
                    .unwrap();
                (0, 6, 1 + ordinal as u64)
            }
            Ok(ColorValue::Moving(..)) => unreachable!(),
            Err(_) => (4, 7, 0),
        };
        assert_eq!(
            (actual.status, actual.tag, actual.bits),
            (code, tag, bits),
            "{key:?} {pool:?}"
        );
        if actual.entry == u32::MAX {
            assert_eq!((actual.first, actual.count), (0, key.len() as u32));
        } else {
            let n = actual.entry as usize;
            assert_eq!(theme::name_bit(tokens[n]), bit);
            assert_eq!(
                (actual.first, actual.count),
                (rows[n * 6 + 2], rows[n * 6 + 3])
            );
        }
        counts[0] += u32::from(code == 0);
        counts[1] += u32::from(check_role(g.pick(&[
            "secondary-label",
            "Label",
            "CanvasText",
            "-exact-label",
            "-exact-secondary-label",
            "-exact-CanvasText",
            "buttontext",
            "Canvas",
            "label ",
            "-missing",
            "",
            "not-a-role",
            "var(--exact-label,red)",
            "accentcolortext",
        ])));
    }
}

fn cascade(g: &mut Rng, counts: &mut [u32; 3]) {
    let mut tree = StyleTree::new();
    let mut ops = vec![];
    let mut nodes = [0; 32];
    let mut children: [Vec<u32>; 16] = Default::default();
    let root = if g.n(2) == 0 {
        16.0
    } else {
        1.0 + (g.n(800) as f32) * 0.125
    };
    tree.set_root_font_size(root).unwrap();
    for i in 0..16 {
        let id = i as u32;
        nodes[2 * i] = id as u64;
        if i > 0 {
            let p = g.n(i);
            nodes[2 * i + 1] = (p + 1) as u64;
            children[p].push(id);
        }
        ops.push(StyleOp::CreateView {
            id,
            node_type: NodeType::View,
        });
        let mut s = StyleProps::default();
        if g.n(4) == 0 {
            s.mask.set(StyleId::Direction);
            s.direction = if g.n(2) == 0 {
                Direction::Ltr
            } else {
                Direction::Rtl
            };
        }
        if g.n(4) == 0 {
            s.mask.set(StyleId::FontSize);
            s.font_size = (g.n(801) as f32) * 0.125;
        }
        ops.push(StyleOp::SetStyle {
            id,
            patch: Box::new(s),
        });
    }
    for (i, kids) in children.into_iter().enumerate() {
        ops.push(StyleOp::SetChildren {
            id: i as u32,
            children: kids,
        });
    }
    ops.push(StyleOp::AttachRoot { id: 0 });
    tree.apply(&ops).unwrap();
    let mut rows = [0; 64];
    let batch = k::KsTreeBatch {
        nodes: 16,
        ..Default::default()
    };
    for id in 0..16 {
        let n = tree.node(id).unwrap();
        let pair =
            k::ks_style_node_ref_value(n.style.direction as u32, n.style.font_size.to_bits())
                .unwrap();
        let mask = |d: bool, f: bool| u32::from(d) | (u32::from(f) << 1);
        let own = mask(
            n.style.mask.has(StyleId::Direction),
            n.style.mask.has(StyleId::FontSize),
        );
        let written = mask(
            n.style.written.has(StyleId::Direction),
            n.style.written.has(StyleId::FontSize),
        );
        assert!(
            k::ks_style_node_ref_set(&mut rows, id + 1, own, written, 0, 0, pair, 0, 0).unwrap()
        );
        let loan = k::ks_style_node_ref_lend(
            &batch,
            &nodes,
            &rows,
            id + 1,
            if root == 16.0 { 0 } else { 2 },
            root.to_bits(),
        )
        .unwrap();
        let dir = n.computed_row(StyleId::Direction, |r| r.direction as u32);
        let size = n.computed_row(StyleId::FontSize, |r| r.font_size.to_bits());
        assert_eq!(
            k::ks_style_node_ref_computed_row(loan, StyleId::Direction.bit()).unwrap(),
            dir
        );
        assert_eq!(
            k::ks_style_node_ref_computed_row(loan, StyleId::FontSize.bit()).unwrap(),
            size
        );
        counts[2] += u32::from(
            n.source_of(StyleId::FontSize)
                .is_some_and(|source| source != id),
        );
    }
}

fn main() {
    let mut g = Rng(0x1e7a_53c1);
    let mut counts = [0; 3];
    for _ in 0..62_500 {
        colors(&mut g, &mut counts);
        cascade(&mut g, &mut counts);
    }
    assert!(counts.iter().all(|n| (1..1_000_000).contains(n)));
    println!("1000000 {counts:?}");
}

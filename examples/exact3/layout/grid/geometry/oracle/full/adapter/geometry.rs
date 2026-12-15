#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
#[cfg(gd_capture)]
use crate::ref_geometry as reference;
use crate::{
    style::{content, ContentAlign},
    wire::*,
};
use exact_layout::*;

pub(crate) fn sides(values: [U; 4]) -> LayoutSides {
    let mut x = vec![5];
    x.extend(values.map(raw));
    read_sides(&call!(&x, trbl(reference::sides(values))))
}
pub(crate) fn logical_sides(w: Writing, s: LayoutSides) -> [[U; 2]; 2] {
    let mut x = vec![6];
    x.extend(writing(w));
    x.extend(trbl(s));
    let y = call!(
        &x,
        reference::logical_sides(w, s)
            .into_iter()
            .flatten()
            .map(raw)
            .collect::<Vec<_>>()
    );
    [[u(y[0]), u(y[1])], [u(y[2]), u(y[3])]]
}
pub(crate) fn logical_edges<T: Copy>(w: Writing, values: [T; 4]) -> [[T; 2]; 2] {
    let mut x = vec![7];
    x.extend(writing(w));
    x.extend(0..4);
    let y = call!(
        &x,
        reference::logical_edges(w, [0, 1, 2, 3])
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    [
        [values[y[0] as usize], values[y[1] as usize]],
        [values[y[2] as usize], values[y[3] as usize]],
    ]
}
pub(crate) fn logical_size(w: Writing, s: LayoutSize) -> [U; 2] {
    let [a, b] = writing(w);
    let y = call!(
        &[8, a, b, raw(s.width), raw(s.height)],
        reference::logical_size(w, s).map(raw)
    );
    [u(y[0]), u(y[1])]
}
pub(crate) fn physical_size(w: Writing, s: [U; 2]) -> LayoutSize {
    let [a, b] = writing(w);
    let y = call!(&[9, a, b, raw(s[0]), raw(s[1])], {
        let p = reference::physical_size(w, s);
        [raw(p.width), raw(p.height)]
    });
    LayoutSize {
        width: u(y[0]),
        height: u(y[1]),
    }
}
pub(crate) fn physical_offset(
    w: Writing,
    parent: [U; 2],
    child: [U; 2],
    origin: [i64; 2],
) -> LayoutPoint {
    let mut x = vec![10];
    x.extend(writing(w));
    x.extend(parent.map(raw));
    x.extend(child.map(raw));
    for v in origin {
        x.extend(wide(v as u64))
    }
    x.push(cfg!(debug_assertions) as u32);
    let y = call!(&x, {
        let p = reference::physical_offset(w, parent, child, origin);
        [raw(p.x), raw(p.y)]
    });
    LayoutPoint {
        x: u(y[0]),
        y: u(y[1]),
    }
}
pub(crate) fn union(a: LayoutRect, b: LayoutRect, offset: LayoutPoint) -> LayoutRect {
    let mut x = vec![11];
    x.extend(rect(a));
    x.extend(rect(b));
    x.extend([raw(offset.x), raw(offset.y)]);
    read_rect(&call!(&x, rect(reference::union(a, b, offset))))
}
pub(crate) fn border_box(size: LayoutSize) -> LayoutRect {
    read_rect(&call!(
        &[12, raw(size.width), raw(size.height)],
        rect(reference::border_box(size))
    ))
}
pub(crate) fn item_alignment(
    parent: &BoxStyle,
    child: &BoxStyle,
    axis: usize,
) -> (AlignSelf, bool) {
    let mut x = vec![13];
    align_style(&mut x, parent, true);
    align_style(&mut x, child, false);
    x.push(axis_word(axis));
    let y = call!(&x, {
        let (a, b) = reference::item_alignment(parent, child, axis);
        [a as u32, b as u32]
    });
    (align(y[0]), y[1] != 0)
}
pub(crate) fn box_edges(
    style: &BoxStyle,
    inline: Option<U>,
    calc: &CalcTable,
) -> Result<[U; 2], UnitDiagnostic> {
    let mut x = style_words(16, style);
    x.extend(optional(inline));
    table(&mut x, calc);
    let y = call!(
        &x,
        answer(reference::box_edges(style, inline, calc), |a| a
            .map(raw)
            .to_vec())
    );
    diagnostic(y[0])?;
    Ok([u(y[1]), u(y[2])])
}
pub(crate) fn resolve_fit_inline_width(
    style: &BoxStyle,
    offer: U,
    basis: Option<U>,
    sizes: MinMaxSizes,
    calc: &CalcTable,
) -> Result<U, UnitDiagnostic> {
    let mut x = style_words(17, style);
    x.push(raw(offer));
    x.extend(optional(basis));
    x.extend([raw(sizes.min_content), raw(sizes.max_content)]);
    table(&mut x, calc);
    let y = call!(
        &x,
        answer(
            reference::resolve_fit_inline_width(style, offer, basis, sizes, calc),
            |a| vec![raw(a)]
        )
    );
    diagnostic(y[0])?;
    Ok(u(y[1]))
}
pub(crate) fn apply_container_inline_keywords(
    style: &BoxStyle,
    input: &IntrinsicInput,
    sizes: MinMaxSizes,
    limits: [U; 2],
    edges: U,
) -> MinMaxSizes {
    let mut x = style_words(18, style);
    x.extend([
        input.ignore_inline_bounds as u32,
        input.ignore_preferred_inline_size as u32,
        raw(sizes.min_content),
        raw(sizes.max_content),
        raw(limits[0]),
        raw(limits[1]),
        raw(edges),
    ]);
    let y = call!(&x, {
        let s = reference::apply_container_inline_keywords(style, input, sizes, limits, edges);
        [raw(s.min_content), raw(s.max_content)]
    });
    MinMaxSizes {
        min_content: u(y[0]),
        max_content: u(y[1]),
    }
}
pub(crate) fn clamp_stretch(
    style: &BoxStyle,
    axis: usize,
    size: U,
    basis: Option<U>,
    inline: Option<U>,
    calc: &CalcTable,
) -> Result<U, UnitDiagnostic> {
    let mut x = style_words(19, style);
    x.extend([axis_word(axis), raw(size)]);
    x.extend(optional(basis));
    x.extend(optional(inline));
    table(&mut x, calc);
    let y = call!(
        &x,
        answer(
            reference::clamp_stretch(style, axis, size, basis, inline, calc),
            |a| vec![raw(a)]
        )
    );
    diagnostic(y[0])?;
    Ok(u(y[1]))
}
pub(crate) fn cyclic_baseline(
    style: &BoxStyle,
    lines: Baselines,
    last: bool,
    calc: &CalcTable,
) -> bool {
    let mut x = style_words(20, style);
    x.extend(optional(lines.first));
    x.extend(optional(lines.last));
    x.push(last as u32);
    table(&mut x, calc);
    call!(
        &x,
        [reference::cyclic_baseline(style, lines, last, calc) as u32]
    )[0] != 0
}
pub(crate) fn row_dependent_ratio(style: &BoxStyle) -> bool {
    call!(
        &style_words(21, style),
        [reference::row_dependent_ratio(style) as u32]
    )[0] != 0
}
pub(crate) fn non_scrolling_overflow(style: &BoxStyle) -> bool {
    call!(
        &style_words(22, style),
        [reference::non_scrolling_overflow(style) as u32]
    )[0] != 0
}

pub(crate) struct BoxGeometry {
    pub writing: Writing,
    pub padding: LayoutSides,
    pub border: LayoutSides,
    pub start: [U; 2],
    pub edges: [U; 2],
    pub basis: [Option<U>; 2],
    pub definite_block: bool,
    pub ratio_minimum: [bool; 2],
    pub(crate) ratio: Option<AspectRatio>,
    pub(crate) ignore_own_size: [bool; 2],
    pub(crate) ratio_edges: [U; 2],
    pub limits: [[U; 2]; 2],
    pub available: [Available; 2],
    pub env: EnvRevision,
    pub align: [ContentAlign; 2],
}
impl BoxGeometry {
    fn words(&self) -> Vec<u32> {
        let mut x = writing(self.writing).to_vec();
        x.extend(trbl(self.padding));
        x.extend(trbl(self.border));
        x.extend(self.start.map(raw));
        x.extend(self.edges.map(raw));
        x.extend(self.basis.map(|o| raw(o.unwrap_or_default())));
        x.extend([
            axes(self.basis.map(|o| o.is_some())),
            self.definite_block as u32,
            axes(self.ratio_minimum),
            self.ratio.is_some() as u32,
            axes(self.ignore_own_size),
        ]);
        x.extend(self.ratio_edges.map(raw));
        for v in self.limits {
            x.extend(v.map(raw))
        }
        for v in self.available {
            x.extend(offer(v))
        }
        x.extend(wide(self.env.0));
        x.extend(self.align.map(|a| a as u32));
        x.extend(ratio(self.ratio));
        x
    }
    pub fn new(
        style: &BoxStyle,
        kind: &QuestionKind,
        calc: &CalcTable,
    ) -> Result<Self, UnitDiagnostic> {
        let mut x = style_words(23, style);
        match kind {
            QuestionKind::Layout(s) | QuestionKind::Measure(s) => {
                x.push(matches!(kind, QuestionKind::Measure(_)) as u32);
                space_words(&mut x, s);
                x.extend(s.ignore_own_size.map(u32::from));
                x.extend(s.ignore_own_bounds.map(u32::from));
            }
            QuestionKind::Intrinsic(i) => {
                x.push(2);
                x.extend(writing(i.writing));
                x.extend(wide(i.env.0));
                x.extend([0; 7]);
                x.extend(optional(i.definite_block));
                x.push(0);
                for v in i.percent_basis {
                    x.extend(optional(v))
                }
                x.extend([0, 0, i.ignore_inline_bounds as u32, 0]);
            }
        }
        table(&mut x, calc);
        let y = call!(
            &x,
            answer(reference::BoxGeometry::new(style, kind, calc), |g| g
                .to_wire()
                .words())
        );
        diagnostic(y[0])?;
        let v = &y[1..];
        Ok(Self {
            writing: read_writing(v),
            padding: read_sides(&v[2..]),
            border: read_sides(&v[6..]),
            start: [u(v[10]), u(v[11])],
            edges: [u(v[12]), u(v[13])],
            basis: core::array::from_fn(|i| (v[16] & (1 << i) != 0).then(|| u(v[14 + i]))),
            definite_block: v[17] != 0,
            ratio_minimum: flags(v[18]),
            ratio: (v[19] != 0)
                .then(|| AspectRatio::new(f32::from_bits(v[35]), f32::from_bits(v[36]))),
            ignore_own_size: flags(v[20]),
            ratio_edges: [u(v[21]), u(v[22])],
            limits: [[u(v[23]), u(v[24])], [u(v[25]), u(v[26])]],
            available: [read_offer(&v[27..]), read_offer(&v[29..])],
            env: EnvRevision(join(&v[31..])),
            align: [content(v[33]), content(v[34])],
        })
    }
    pub fn set_ratio_size(&mut self, style: &BoxStyle, to: usize, from: U) {
        let mut x = style_words(24, style);
        x.extend(self.words());
        x.extend([axis_word(to), raw(from)]);
        let y = call!(&x, {
            let mut g = reference::BoxGeometry::from_wire(self);
            g.set_ratio_size(style, to, from);
            [
                raw(g.basis[0].unwrap_or_default()),
                raw(g.basis[1].unwrap_or_default()),
                axes(g.basis.map(|o| o.is_some())),
                axes(g.ratio_minimum),
            ]
        });
        self.basis = core::array::from_fn(|i| (y[2] & (1 << i) != 0).then(|| u(y[i])));
        self.ratio_minimum = flags(y[3]);
    }
}

pub(crate) struct ItemGeometry {
    pub align: [AlignSelf; 2],
    pub safe: [bool; 2],
    pub margin: [[Option<U>; 2]; 2],
    pub space: ConstraintSpace,
    pub origin: [i64; 2],
    pub size: [U; 2],
    pub fit_inline: bool,
}
impl ItemGeometry {
    #[cfg(gd_capture)]
    fn reference(&self) -> reference::ItemGeometry {
        reference::ItemGeometry {
            align: self.align,
            safe: self.safe,
            margin: self.margin,
            space: self.space,
            origin: self.origin,
            size: self.size,
            fit_inline: self.fit_inline,
        }
    }
    fn words(&self, x: &mut Vec<u32>) {
        x.extend(self.align.map(|a| a as u32));
        x.push(axes(self.safe));
        let mut mask = 0;
        for (i, v) in self.margin.into_iter().flatten().enumerate() {
            mask |= (v.is_some() as u32) << i;
            x.push(raw(v.unwrap_or_default()));
        }
        x.push(mask);
        for n in self.origin {
            x.extend(wide(n as u64))
        }
        x.extend(self.size.map(raw));
        x.push(self.fit_inline as u32);
    }
    fn space_words(&self, x: &mut Vec<u32>) {
        space_words(x, &self.space);
        x.push(self.space.new_formatting_context as u32);
    }
    pub fn new(
        parent: (&BoxGeometry, &BoxStyle),
        item: (&BoxStyle, bool),
        area: [(i64, U); 2],
        measure: bool,
        calc: &CalcTable,
    ) -> Result<Self, UnitDiagnostic> {
        let mut x = style_words(25, item.0);
        x.extend(writing(parent.0.writing));
        x.extend(wide(parent.0.env.0));
        align_style(&mut x, parent.1, true);
        x.push(item.1 as u32);
        for (start, size) in area {
            x.extend(wide(start as u64));
            x.push(raw(size))
        }
        x.push(measure as u32);
        table(&mut x, calc);
        let y = call!(
            &x,
            answer(
                reference::ItemGeometry::new(
                    (&reference::BoxGeometry::from_wire(parent.0), parent.1),
                    item,
                    area,
                    measure,
                    calc
                ),
                |g| {
                    let temp = Self {
                        align: g.align,
                        safe: g.safe,
                        margin: g.margin,
                        space: g.space,
                        origin: g.origin,
                        size: g.size,
                        fit_inline: g.fit_inline,
                    };
                    let mut dst = vec![];
                    temp.words(&mut dst);
                    temp.space_words(&mut dst);
                    dst
                }
            )
        );
        diagnostic(y[0])?;
        let v = &y[1..];
        let space = ConstraintSpace {
            writing: read_writing(&v[15..]),
            env: EnvRevision(join(&v[17..])),
            available: [read_offer(&v[19..]), read_offer(&v[21..])],
            fixed: [read_fixed(&v[23..]), read_fixed(&v[26..])],
            percent_basis: [option(&v[29..]), option(&v[31..])],
            new_formatting_context: v[33] != 0,
            ..Default::default()
        };
        Ok(Self {
            align: [align(v[0]), align(v[1])],
            safe: flags(v[2]),
            margin: core::array::from_fn(|a| {
                core::array::from_fn(|b| {
                    let i = a * 2 + b;
                    (v[7] & (1 << i) != 0).then(|| u(v[i + 3]))
                })
            }),
            origin: [join(&v[8..]) as i64, join(&v[10..]) as i64],
            size: [u(v[12]), u(v[13])],
            fit_inline: v[14] != 0,
            space,
        })
    }
    pub fn ratio_block_size(
        &self,
        style: &BoxStyle,
        edges: U,
        calc: &CalcTable,
    ) -> Result<Option<U>, UnitDiagnostic> {
        let mut x = style_words(27, style);
        self.words(&mut x);
        self.space_words(&mut x);
        x.push(raw(edges));
        table(&mut x, calc);
        let y = call!(
            &x,
            answer(self.reference().ratio_block_size(style, edges, calc), |o| {
                optional(o).to_vec()
            })
        );
        diagnostic(y[0])?;
        Ok(option(&y[1..]))
    }
    pub fn baseline(
        &self,
        parent: Writing,
        axis: usize,
        size: U,
        lines: Baselines,
    ) -> Option<(U, bool)> {
        let mut x = vec![15];
        self.words(&mut x);
        x.extend(writing(self.space.writing));
        x.extend(writing(parent));
        x.extend([axis_word(axis), raw(size)]);
        x.extend(optional(lines.first));
        x.extend(optional(lines.last));
        let y = call!(
            &x,
            self.reference()
                .baseline(parent, axis, size, lines)
                .map(|(v, last)| [1, raw(v), last as u32])
                .unwrap_or_default()
        );
        (y[0] != 0).then(|| (u(y[1]), y[2] != 0))
    }
    pub fn offset(&self, axis: usize, child_size: U) -> i64 {
        let mut x = vec![14];
        self.words(&mut x);
        x.extend([
            axis_word(axis),
            raw(child_size),
            cfg!(debug_assertions) as u32,
        ]);
        join(&call!(
            &x,
            wide(self.reference().offset(axis, child_size) as u64)
        )) as i64
    }
}

// Defer missing-index failures to K. Projection also sees fields the
// natural-height walk skips after a conclusive earlier test.
fn missing(v: LengthValue, calc: &CalcTable) -> bool {
    matches!(v, LengthValue::Calc(id) if id.0 as usize >= calc.gd_geo_table().1.len())
}
fn basis_reply(v: LengthValue, calc: &CalcTable) -> u32 {
    if missing(v, calc) {
        2
    } else {
        v.reads_basis(calc) as u32
    }
}
fn tree_row_tag(t: &GridTrackSize, calc: &CalcTable, out: &mut Vec<u32>) {
    use GridTrackSize::*;
    let operand = |v, shift: u32| {
        let reply = basis_reply(v, calc);
        ((reply & 1) << (8 + shift)) | ((reply >> 1) << (10 + shift))
    };
    let tag = match t {
        Auto => 0,
        MinContent => 1,
        MaxContent => 2,
        Length(v) => 3 | operand(*v, 0),
        Fr(_) => 4,
        FitContent(v) => 6 | operand(*v, 0),
        MinLength([a, b]) => 7 | operand(*a, 0) | operand(*b, 1),
        MinMax(pair) => {
            out.push(5);
            tree_row_tag(&pair.0, calc, out);
            tree_row_tag(&pair.1, calc, out);
            return;
        }
    };
    out.push(tag);
}

fn length_tag(v: LengthValue) -> u32 {
    use LengthValue::*;
    match v {
        Auto => 0,
        Px(_) => 1,
        Percent(_) => 2,
        AuthoredPercent(_) => 3,
        Calc(_) => 4,
        Keyword(_) => 5,
    }
}

fn node_words(x: &mut Vec<u32>, tree: &dyn LayoutTree, node: NodeKey, s: &BoxStyle) {
    let calc = tree.calc_table();
    let resolve = |value| {
        if missing(value, calc) {
            (3, 0)
        } else {
            match resolve_length(value, None, calc) {
                Ok(None) => (0, 0),
                Ok(Some(x)) => (1, x.raw() as u32),
                Err(_) => (2, 0),
            }
        }
    };
    let (size, raw) = resolve(s.size[1]);
    let (minimum, min_raw) = resolve(s.min_size[1]);
    let g = s.scrollbar_gutter;
    let d = tree.deps(node);
    let start = 2 + x[1] as usize;
    let children = tree.children(node);
    let rows = &mut *x;
    let tracks = rows.len() - start;
    for t in s.grid.rows.iter().chain(&s.grid_container.auto_tracks[1]) {
        tree_row_tag(t, calc, rows);
    }
    let source = tree
        .leaf_source(node)
        .flatten()
        .map_or(2, |x| x.natural_block_is_final() as u32);
    let words: [u32; 38] = [
        s.display as u32,
        s.position as u32,
        s.float as u32,
        s.writing.mode as u32,
        s.aspect_ratio.is_some() as u32,
        length_tag(s.size[0]),
        length_tag(s.size[1]),
        size,
        raw,
        minimum,
        min_raw,
        length_tag(s.max_size[1]),
        s.overflow[0] as u32,
        s.overflow[1] as u32,
        g.top.raw() as u32,
        g.right.raw() as u32,
        g.bottom.raw() as u32,
        g.left.raw() as u32,
        s.columns.is_some() as u32,
        s.grid_container.auto_repeat[1].is_some() as u32,
        basis_reply(s.gap[1], calc),
        (!tree.text(node).is_empty()) as u32,
        tree.text_style(node).properties.is_some() as u32,
        (d.percentage[1] != 0) as u32,
        (d.calc[1] != 0) as u32,
        (d.available_block != 0) as u32,
        s.flex_wrap as u32,
        s.flex_direction as u32,
        length_tag(s.flex_basis),
        tree.has_measured_leaf(node) as u32,
        source,
        basis_reply(s.min_size[1], calc),
        basis_reply(s.max_size[1], calc),
        0,
        word_count(children.len()),
        word_count(tracks),
        word_count((rows.len() - start - tracks)),
        (tree.hints(node).unproven_natural_height != 0) as u32,
    ];
    x.splice(start..start, words);
    x[1] += 38;
}
pub(crate) fn natural_grid_item(tree: &dyn LayoutTree, node: NodeKey, s: &BoxStyle) -> bool {
    let mut x = vec![26, 0];
    node_words(&mut x, tree, node, s);
    let mut visits = vec![node];
    #[cfg(gd_capture)]
    {
        let proxy = crate::capture::Visits {
            tree,
            keys: Default::default(),
            unproven: false,
        };
        let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            reference::natural_grid_item(&proxy, node, s)
        }));
        for k in proxy.keys.into_inner() {
            let parent = tree.parent(k).unwrap();
            let index = visits.iter().position(|&id| id == parent).unwrap();
            let ordinal = tree
                .children(parent)
                .iter()
                .position(|&id| id == k)
                .unwrap();
            crate::capture::record(&x, &[2, word_count(index), word_count(ordinal)]);
            visits.push(k);
            node_words(&mut x, tree, k, tree.style(k));
        }
        let answer = answer.unwrap_or_else(|payload| {
            crate::capture::record(&x, &[]);
            std::panic::resume_unwind(payload)
        });
        crate::capture::record(&x, &[answer as u32, 0, 0]);
        answer
    }
    #[cfg(not(gd_capture))]
    loop {
        let y = call!(&x, []);
        if y[0] != 2 {
            return y[0] != 0;
        }
        let k = tree.children(visits[y[1] as usize])[y[2] as usize];
        visits.push(k);
        node_words(&mut x, tree, k, tree.style(k));
    }
}

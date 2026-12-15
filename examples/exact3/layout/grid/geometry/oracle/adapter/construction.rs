// The API owns the calc table, edge resolution and private ratio components.
// No style, table or borrowed pointer survives a K call.
const ABSENT: i64 = 1 << 31;
fn raw_word(v: LayoutUnit) -> i64 {
    v.raw() as i64
}
fn maybe(v: Option<LayoutUnit>) -> i64 {
    v.map_or(ABSENT, raw_word)
}
fn as_unit(v: i64) -> LayoutUnit {
    LayoutUnit::from_raw(v as i32)
}
fn from_optional(v: i64) -> Option<LayoutUnit> {
    (v != ABSENT).then(|| as_unit(v))
}
fn axes(bits: i64) -> [bool; 2] {
    [bits & 1 != 0, bits & 2 != 0]
}
fn mask([x, y]: [bool; 2]) -> i64 {
    x as i64 | ((y as i64) << 1)
}
fn avail(a: Available) -> [i64; 2] {
    match a {
        Available::Definite(v) => [0, raw_word(v)],
        Available::MinContent => [1, 0],
        Available::MaxContent => [2, 0],
    }
}
fn as_available(a: &[i64]) -> Available {
    match a[0] {
        0 => Available::Definite(as_unit(a[1])),
        1 => Available::MinContent,
        2 => Available::MaxContent,
        _ => unreachable!(),
    }
}
fn side_words(s: LayoutSides) -> [i64; 4] {
    [s.top, s.right, s.bottom, s.left].map(raw_word)
}
fn checked(code: u32) -> Result<(), UnitDiagnostic> {
    use UnitDiagnostic::*;
    assert_ne!(code, 0);
    if code == 1 {
        Ok(())
    } else {
        Err([
            NanInput,
            ZeroDenominator,
            Saturated,
            FactorClamped,
            NeedsIntrinsicSize,
        ][(code - 2) as usize])
    }
}
fn project_style(dst: &mut [i64], s: &BoxStyle, basis: [Option<LayoutUnit>; 2], calc: &CalcTable) {
    let [x, y] = s.aspect_ratio.map_or([0; 2], AspectRatio::gd_support_words);
    dst[..10].copy_from_slice(&[
        s.writing.mode as i64,
        s.writing.direction as i64,
        s.box_sizing as i64,
        s.aspect_ratio.is_some() as i64,
        x as i64,
        y as i64,
        s.aspect_ratio_content_box as i64,
        s.overflow[0] as i64,
        s.overflow[1] as i64,
        s.display as i64,
    ]);
    for (n, v) in [s.size, s.min_size, s.max_size]
        .into_iter()
        .flatten()
        .enumerate()
    {
        let p = 10 + 4 * n;
        use LengthValue::*;
        let words = match v {
            Auto => [0; 4],
            Keyword(k) => [5, k as i64, 0, 0],
            Px(x) | Percent(x) => [length_kind(v) as i64, x.to_bits() as i64, 0, 0],
            AuthoredPercent(_) | Calc(_) => {
                let (code, raw) = length_reply(v, basis[n % 2], calc);
                [4, 0, code as i64, raw as i64]
            }
        };
        dst[p..p + 4].copy_from_slice(&words);
    }
}
impl BoxGeometry {
    pub fn new(
        s: &BoxStyle,
        kind: &QuestionKind,
        calc: &CalcTable,
    ) -> Result<Self, UnitDiagnostic> {
        let mut a = [0; 69];
        let (writing, basis, env) = match kind {
            QuestionKind::Intrinsic(v) => {
                a[39] = 1;
                a[41] = maybe(v.definite_block);
                a[45] = v.ignore_inline_bounds as i64;
                (v.writing, v.percent_basis, v.env)
            }
            QuestionKind::Measure(v) | QuestionKind::Layout(v) => {
                for i in 0..2 {
                    a[40 + i] = maybe(v.fixed[i].map(|x| x.0));
                    a[42 + i] = v.fixed[i].is_some_and(|x| x.1 .0) as i64;
                    a[46 + 2 * i..48 + 2 * i].copy_from_slice(&avail(v.available[i]));
                }
                a[44] = mask(v.ignore_own_size);
                a[45] = mask(v.ignore_own_bounds);
                (v.writing, v.percent_basis, v.env)
            }
        };
        let padding = sides(resolve_nonneg_edges(&s.padding, basis[0], calc)?);
        let border = s.padding_edge_inset();
        project_style(&mut a, s, basis, calc);
        a[34..39].copy_from_slice(&[
            writing.mode as i64,
            writing.direction as i64,
            env.0 as i64,
            maybe(basis[0]),
            maybe(basis[1]),
        ]);
        a[50..54].copy_from_slice(&side_words(padding));
        a[54..58].copy_from_slice(&side_words(border));
        a[58..62].copy_from_slice(&side_words(s.scrollbar_gutter));
        match resolve_margins(s, basis[0], calc) {
            Ok(v) => a[63..67].copy_from_slice(&v.map(raw_word)),
            Err(e) => a[62] = 2 + e as i64,
        }
        a[67] = s.justify_content as i64;
        a[68] = s.align_content as i64;
        let mut r = [0; 22];
        checked(ffi::gd_geo_box(&a, &mut r).unwrap())?;
        use ContentAlign::*;
        let content = |n: i64| [Start, End, Center, Between, Around, Evenly, Stretch][n as usize];
        Ok(Self {
            writing,
            padding,
            border,
            env,
            start: [r[0], r[1]].map(as_unit),
            edges: [r[2], r[3]].map(as_unit),
            basis: [r[4], r[5]].map(from_optional),
            definite_block: r[6] != 0,
            ratio_minimum: axes(r[7]),
            ratio: s.aspect_ratio.filter(|_| r[8] != 0),
            ignore_own_size: axes(r[9]),
            ratio_edges: [r[10], r[11]].map(as_unit),
            limits: [[r[12], r[13]].map(as_unit), [r[14], r[15]].map(as_unit)],
            available: [as_available(&r[16..]), as_available(&r[18..])],
            align: [content(r[20]), content(r[21])],
        })
    }
    pub fn set_ratio_size(&mut self, s: &BoxStyle, to: usize, from: LayoutUnit) {
        let [x, y] = self.ratio.map_or([0; 2], AspectRatio::gd_support_words);
        let a = [
            self.ratio.is_some() as i64,
            mask(self.ignore_own_size),
            raw_word(self.ratio_edges[0]),
            raw_word(self.ratio_edges[1]),
            raw_word(self.limits[0][0]),
            raw_word(self.limits[0][1]),
            raw_word(self.limits[1][0]),
            raw_word(self.limits[1][1]),
            x as i64,
            y as i64,
            self.writing.mode as i64,
            self.writing.direction as i64,
            mask(self.ratio_minimum),
            maybe(self.basis[0]),
            maybe(self.basis[1]),
            to as i64,
            raw_word(from),
            length_kind(s.min_size[to]) as i64,
            0,
            s.overflow[to] as i64,
        ];
        let mut r = [0; 3];
        assert_eq!(ffi::gd_geo_ratio(&a, &mut r).unwrap(), 1);
        self.basis = [r[0], r[1]].map(from_optional);
        self.ratio_minimum = axes(r[2]);
    }
}
impl ItemGeometry {
    pub fn new(
        (p, ps): (&BoxGeometry, &BoxStyle),
        (s, measured): (&BoxStyle, bool),
        area: [(i64, LayoutUnit); 2],
        measure: bool,
        calc: &CalcTable,
    ) -> Result<Self, UnitDiagnostic> {
        let mut basis = [0; 2];
        assert_eq!(
            ffi::gd_geo_child_basis(
                p.writing.mode as u32,
                s.writing.mode as u32,
                measure as u32,
                area[0].1.raw(),
                area[1].1.raw(),
                &mut basis
            )
            .unwrap(),
            1
        );
        let percent_basis = basis.map(from_optional);
        let mut a = [0; 61];
        project_style(&mut a, s, percent_basis, calc);
        let alignment = [0, 1].map(|i| item_alignment(ps, s, i));
        a[34..48].copy_from_slice(&[
            p.writing.mode as i64,
            p.writing.direction as i64,
            p.env.0 as i64,
            area[0].0,
            raw_word(area[0].1),
            area[1].0,
            raw_word(area[1].1),
            alignment[0].0 as i64,
            alignment[0].1 as i64,
            alignment[1].0 as i64,
            alignment[1].1 as i64,
            measured as i64,
            measure as i64,
            s.leaf_sizing.is_replaced() as i64,
        ]);
        for (n, v) in s.margin.into_iter().enumerate() {
            let (status, value) = length_reply(v, Some(area[0].1), calc);
            a[48 + 2 * n] = status as i64;
            a[49 + 2 * n] = value as i64;
        }
        match box_edges(s, percent_basis[0], calc) {
            Ok(edges) => a[57..59].copy_from_slice(&edges.map(raw_word)),
            Err(e) => a[56] = 2 + e as i64,
        }
        a[59] = raw_word(s.gutter_extent(0));
        a[60] = raw_word(s.gutter_extent(1));
        let mut r = [0; 15];
        checked(ffi::gd_geo_child(&a, &mut r).unwrap())?;
        Ok(Self {
            align: alignment.map(|x| x.0),
            safe: axes(r[14]),
            margin: [
                [r[0], r[1]].map(from_optional),
                [r[2], r[3]].map(from_optional),
            ],
            space: ConstraintSpace {
                percent_basis,
                available: [as_available(&r[4..]), as_available(&r[6..])],
                fixed: [0, 1]
                    .map(|i| from_optional(r[8 + i]).map(|v| (v, Definite(r[12 + i] != 0)))),
                new_formatting_context: r[11] != 0,
                writing: s.writing,
                env: p.env,
                ..Default::default()
            },
            origin: area.map(|x| x.0),
            size: area.map(|x| x.1),
            fit_inline: r[10] != 0,
        })
    }
    pub fn ratio_block_size(
        &self,
        s: &BoxStyle,
        edges: LayoutUnit,
        calc: &CalcTable,
    ) -> Result<Option<LayoutUnit>, UnitDiagnostic> {
        let mut a = [0; 45];
        project_style(&mut a, s, self.space.percent_basis, calc);
        let [tag, raw] = avail(self.space.available[1]);
        a[34..42].copy_from_slice(&[
            self.align[1] as i64,
            self.gd_margin_mask(1) as i64,
            maybe(self.space.fixed[0].map(|x| x.0)),
            maybe(self.space.fixed[1].map(|x| x.0)),
            maybe(self.space.percent_basis[1]),
            tag,
            raw,
            raw_word(edges),
        ]);
        match box_edges(s, self.space.percent_basis[0], calc) {
            Ok(e) => a[42] = raw_word(e[1]),
            Err(e) => a[44] = 2 + e as i64,
        }
        a[43] = raw_word(s.gutter_extent(1));
        let mut r = [0];
        checked(ffi::gd_geo_block(&a, &mut r).unwrap())?;
        Ok(from_optional(r[0]))
    }
}

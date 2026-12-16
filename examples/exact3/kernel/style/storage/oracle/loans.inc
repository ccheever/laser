// Each borrow lasts through the synchronous call. The original owner
// retains any interned calculation and color references throughout.
#[derive(Default)]
struct StorageWords(Vec<u64>);

trait StorageField {
    fn lend(&self, words: &mut StorageWords);
}

impl StorageWords {
    fn word(&mut self, n: u32) {
        self.0.extend([0, n.into()]);
    }
    fn len(&mut self, n: usize) {
        self.word(u32::try_from(n).unwrap());
    }
    fn single(&mut self, x: f32) {
        self.0.extend([1, x.to_bits().into()]);
    }
    fn identity(&mut self, n: usize) {
        self.0.extend([3, n as u64]);
    }
    fn text(&mut self, s: &str) {
        self.len(s.len());
        for b in s.bytes() {
            self.word(b.into());
        }
    }
    fn scalar(&mut self, tag: u32, x: f32) {
        self.word(tag);
        self.single(x);
    }
    fn span(&mut self, x: &impl StorageField) -> laser_style::KsRows {
        let first = self.0.len();
        x.lend(self);
        laser_style::KsRows {
            first: u32::try_from(first).unwrap(),
            count: u32::try_from(self.0.len() - first).unwrap(),
            refs: 1,
        }
    }
}

impl StorageField for LineHeight {
    fn lend(&self, w: &mut StorageWords) {
        match *self {
            Self::Normal => w.word(0),
            Self::Number(x) => w.scalar(1, x),
            Self::Length(x) => w.scalar(2, x),
        }
    }
}

impl StorageField for Dimension {
    fn lend(&self, w: &mut StorageWords) {
        match *self {
            Self::Auto => w.word(0),
            Self::Intrinsic(x) => {
                w.word(1);
                w.word(x as u32);
            }
            Self::Points(x) => w.scalar(2, x),
            Self::Percent(x) => w.scalar(3, x),
            Self::Calc(x, y) => {
                w.scalar(4, x);
                w.single(y);
            }
            Self::Env(e, x) => {
                w.word(5);
                w.word(e as u32);
                w.single(x);
            }
            Self::Region(r, e, x) => {
                w.word(6);
                w.word(r as u32);
                w.word(e as u32);
                w.single(x);
            }
            Self::Segment(v, a, b, x) => {
                w.word(7);
                w.word(v as u32);
                w.word(a.into());
                w.word(b.into());
                w.single(x);
            }
            Self::Viewport(v, x) => {
                w.word(8);
                w.word(v as u32);
                w.single(x);
            }
            Self::Compare(ref c) => {
                w.word(9);
                w.identity(c.identity());
            }
        }
    }
}

impl StorageField for ColorValue {
    fn lend(&self, w: &mut StorageWords) {
        match *self {
            Self::Fixed(x) => {
                w.word(0);
                w.word(x.0);
            }
            Self::LightDark(x, y) => {
                w.word(1);
                w.word(x.0);
                w.word(y.0);
            }
            Self::Role(x) => {
                w.word(2);
                w.word(x.into());
            }
            Self::Platform(x) => {
                w.word(3);
                w.word(x.into());
            }
            Self::Wide(x) => {
                w.word(4);
                w.word(x.into());
            }
            Self::Moving(v, x) => {
                w.word(5);
                for n in v {
                    w.word(n as u32);
                }
                w.word(x.into());
            }
            Self::Profiled(x) => {
                w.word(6);
                w.word(x.into());
            }
        }
    }
}

impl StorageField for Option<ColorValue> {
    fn lend(&self, w: &mut StorageWords) {
        w.word(self.is_some().into());
        if let Some(c) = self {
            c.lend(w);
        }
    }
}

impl StorageField for crate::svg::Paint {
    fn lend(&self, w: &mut StorageWords) {
        use crate::svg::PaintFallback as F;
        match self {
            Self::None => w.word(0),
            Self::CurrentColor => w.word(1),
            Self::Color(c) => {
                w.word(2);
                c.lend(w);
            }
            Self::Url(s, f) => {
                w.word(3);
                w.text(s);
                match f {
                    F::Default => w.word(0),
                    F::None => w.word(1),
                    F::CurrentColor => w.word(2),
                    F::Color(c) => {
                        w.word(3);
                        c.lend(w);
                    }
                }
            }
        }
    }
}

impl StorageField for crate::svg::DashArray {
    fn lend(&self, w: &mut StorageWords) {
        w.len(self.0.len());
        for &v in &self.0 {
            w.single(v);
        }
    }
}

impl StorageField for crate::svg::PaintOrder {
    fn lend(&self, w: &mut StorageWords) {
        for v in self.0 {
            w.word(v.into());
        }
    }
}

impl StorageField for crate::svg::MarkerRef {
    fn lend(&self, w: &mut StorageWords) {
        w.word(self.0.is_some().into());
        if let Some(s) = &self.0 {
            w.text(s);
        }
    }
}

impl StorageField for crate::style::TextShadow {
    fn lend(&self, w: &mut StorageWords) {
        w.word(self.shadow().is_some().into());
        if let Some(s) = self.shadow() {
            s.color.lend(w);
            w.single(s.offset.x);
            w.single(s.offset.y);
            w.single(s.blur);
        }
    }
}

impl StorageField for crate::style::symbols::SymbolPalette {
    fn lend(&self, w: &mut StorageWords) {
        w.len(self.0.len());
        for color in &self.0 {
            color.lend(w);
        }
    }
}

impl StorageField for crate::style::FontVariations {
    fn lend(&self, w: &mut StorageWords) {
        w.len(self.axes().len());
        for &(name, val) in self.axes() {
            w.word(name);
            w.single(val);
        }
    }
}

impl StorageField for crate::style::FontFeatures {
    fn lend(&self, w: &mut StorageWords) {
        w.len(self.features().len());
        for &(name, val) in self.features() {
            w.word(name);
            w.word(val);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl StorageWords {
    fn line(&mut self, line: &crate::style::grid::GridLine) {
        use crate::style::grid::GridLine::*;
        match line {
            Auto => self.word(0),
            Line(n) => {
                self.word(1);
                self.word(*n as u32);
            }
            NamedLine(s, n) => {
                self.word(2);
                self.text(s);
                self.word(*n as u32);
            }
            Span(n) => {
                self.word(3);
                self.word((*n).into());
            }
            NamedSpan(s, n) => {
                self.word(4);
                self.text(s);
                self.word((*n).into());
            }
        }
    }

    fn track(&mut self, track: &crate::style::grid::GridTrack) {
        use crate::style::grid::{
            GridFitContent as Fit, GridTrack::*, GridTrackMax as Max, GridTrackMin as Min,
        };
        match track {
            Fr(x) => self.scalar(0, *x),
            Points(x) => self.scalar(1, *x),
            Percent(x) => self.scalar(2, *x),
            Calc(c) => {
                self.word(3);
                self.identity(c.identity());
            }
            Auto => self.word(4),
            MinContent => self.word(5),
            MaxContent => self.word(6),
            FitContent(f) => {
                self.word(7);
                match f {
                    Fit::Points(x) => self.scalar(0, *x),
                    Fit::Percent(x) => self.scalar(1, *x),
                }
            }
            MinMax(lo, hi) => {
                self.word(8);
                match lo {
                    Min::Points(x) => self.scalar(0, *x),
                    Min::Percent(x) => self.scalar(1, *x),
                    Min::Calc(c) => {
                        self.word(2);
                        self.identity(c.identity());
                    }
                    Min::Auto => self.word(3),
                    Min::MinContent => self.word(4),
                    Min::MaxContent => self.word(5),
                }
                match hi {
                    Max::Fr(x) => self.scalar(0, *x),
                    Max::Points(x) => self.scalar(1, *x),
                    Max::Percent(x) => self.scalar(2, *x),
                    Max::Calc(c) => {
                        self.word(3);
                        self.identity(c.identity());
                    }
                    Max::Auto => self.word(4),
                    Max::MinContent => self.word(5),
                    Max::MaxContent => self.word(6),
                }
            }
        }
    }

    fn names(&mut self, lines: &[Vec<String>]) {
        self.len(lines.len());
        for line in lines {
            self.len(line.len());
            for s in line {
                self.text(s);
            }
        }
    }

    fn tracks(&mut self, tracks: &GridTracks) {
        use crate::style::grid::{GridRepeatCount::*, GridTrackComponent::*};
        self.len(tracks.components().len());
        for part in tracks.components() {
            match part {
                Single(t) => {
                    self.word(0);
                    self.track(t);
                }
                Repeat(r) => {
                    self.word(1);
                    match r.count {
                        Count(n) => {
                            self.word(0);
                            self.word(n.into());
                        }
                        AutoFill => self.word(1),
                        AutoFit => self.word(2),
                    }
                    self.len(r.tracks.len());
                    for t in &r.tracks {
                        self.track(t);
                    }
                    self.names(&r.line_names);
                }
            }
        }
        self.names(&tracks.line_names());
        self.text(tracks.css());
    }
}

// Field order and discriminants follow RowValue and its active children.
// The owner pins the payload for the duration of the K comparison.
pub(crate) fn storage_fields(
    owner: &StyleProps,
    id: StyleId,
    row: &RowValue<'_>,
) -> (laser_style::KsRowValue, Vec<u64>) {
    let mut w = StorageWords::default();
    let mut bits = 0;
    let tag = match row {
        RowValue::AspectRatio(r) => {
            w.word(r.auto.into());
            w.word(r.ratio.is_some().into());
            if let Some([a, b]) = r.ratio {
                w.single(a);
                w.single(b);
            }
            3
        }
        RowValue::DashArray(a) => {
            a.lend(&mut w);
            12
        }
        RowValue::TransformOrigin(o) => {
            o.x.lend(&mut w);
            o.y.lend(&mut w);
            14
        }
        RowValue::RotateAxis(r) => {
            for x in r.0 {
                w.single(x);
            }
            26
        }
        RowValue::ColorValue(c) => {
            c.lend(&mut w);
            30
        }
        RowValue::Enum(_) => {
            bits = owner.storage_word(id).0.into();
            32
        }
        RowValue::Tracks(t) => {
            #[cfg(not(target_arch = "wasm32"))]
            w.tracks(t);
            #[cfg(target_arch = "wasm32")]
            {
                w.text(t.css());
                w.word(t.is_finite().into());
                w.word(t.is_valid().into());
            }
            33
        }
        RowValue::Placement(p) => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                w.line(&p.start);
                w.line(&p.end);
            }
            #[cfg(target_arch = "wasm32")]
            {
                w.text(&p.css());
                w.word(p.is_valid().into());
            }
            34
        }
        RowValue::LineHeight(x) => {
            x.lend(&mut w);
            0
        }
        RowValue::ClipPath(_) | RowValue::ShapeOutside(_) => {
            unreachable!("dedicated K shape comparison")
        }
        RowValue::PositionTryFallbacks(x) => {
            let bytes = x.storage_bytes();
            w.len(bytes.len());
            for b in bytes {
                w.word((*b).into());
            }
            4
        }
        RowValue::DragTimeline(x) => {
            w.string(&x.name);
            w.word(x.axis as u32);
            5
        }
        RowValue::AnimationTimeline(x) => {
            w.string(&x.0);
            6
        }
        RowValue::AnimationRange(x) => {
            w.word(x.0.is_some().into());
            if let Some(edges) = &x.0 {
                for edge in edges {
                    w.word(edge.name.is_some().into());
                    if let Some(name) = edge.name {
                        w.word(name as u32);
                    }
                    w.offset(edge.offset);
                }
            }
            7
        }
        RowValue::TimelineScope(x) => {
            use crate::timeline::TimelineScope::*;
            match x {
                None => w.word(0),
                All => w.word(1),
                Names(s) => {
                    w.word(2);
                    w.text(s);
                }
            }
            8
        }
        RowValue::TimelineName(x) => {
            w.string(&x.0);
            9
        }
        RowValue::ViewTimelineInset(x) => {
            for v in x.0 {
                w.word(v.is_some().into());
                if let Some(v) = v {
                    w.offset(v);
                }
            }
            10
        }
        RowValue::Paint(x) => {
            x.lend(&mut w);
            11
        }
        RowValue::Transform(list) => {
            use crate::svg::transform::TransformFn::*;
            w.len(list.0.len());
            for t in &list.0 {
                match *t {
                    Matrix(m) => {
                        w.word(0);
                        for x in m {
                            w.single(x);
                        }
                    }
                    Translate(x, y) => {
                        w.scalar(1, x);
                        w.single(y);
                    }
                    Scale(x, y) => {
                        w.scalar(2, x);
                        w.single(y);
                    }
                    Rotate(x, y, z) => {
                        w.scalar(3, x);
                        w.single(y);
                        w.single(z);
                    }
                    Skew(x, y) => {
                        w.scalar(4, x);
                        w.single(y);
                    }
                }
            }
            13
        }
        RowValue::PaintOrder(x) => {
            x.lend(&mut w);
            15
        }
        RowValue::Marker(x) => {
            x.lend(&mut w);
            16
        }
        RowValue::Filter(list) => {
            use crate::svg::filter::FilterFn::*;
            w.len(list.0.len());
            for f in &list.0 {
                match f {
                    Url(s) => {
                        w.word(0);
                        w.text(s);
                    }
                    Blur(x) => w.scalar(1, *x),
                    Brightness(x) => w.scalar(2, *x),
                    Contrast(x) => w.scalar(3, *x),
                    DropShadow(x, y, r, c) => {
                        w.scalar(4, *x);
                        w.single(*y);
                        w.single(*r);
                        c.lend(&mut w);
                    }
                    Grayscale(x) => w.scalar(5, *x),
                    HueRotate(x) => w.scalar(6, *x),
                    Invert(x) => w.scalar(7, *x),
                    Opacity(x) => w.scalar(8, *x),
                    Saturate(x) => w.scalar(9, *x),
                    Sepia(x) => w.scalar(10, *x),
                }
            }
            17
        }
        RowValue::BackgroundImage(x) => {
            w.image(x);
            18
        }
        RowValue::BoxShadow(list) => {
            w.len(list.0.len());
            for x in &list.0 {
                x.color.lend(&mut w);
                for n in [x.offset.x, x.offset.y, x.blur, x.spread] {
                    w.single(n);
                }
                w.word(x.inset.into());
            }
            19
        }
        RowValue::BackdropFilter(list) => {
            use crate::style::BackdropOp::*;
            w.len(list.0.len());
            for f in &list.0 {
                match *f {
                    Blur(x) => w.scalar(0, x),
                    Saturate(x) => w.scalar(1, x),
                }
            }
            20
        }
        RowValue::TextShadow(x) => {
            x.lend(&mut w);
            21
        }
        RowValue::FontVariations(x) => {
            x.lend(&mut w);
            22
        }
        RowValue::FontFeatures(x) => {
            x.lend(&mut w);
            23
        }
        RowValue::MaskImage(x) => {
            w.image(x);
            24
        }
        RowValue::CornerShape(x) => {
            use crate::corner::Corner::*;
            for c in x.0 {
                match c {
                    Superellipse(n) => w.scalar(0, n),
                    AppleContinuous => w.word(1),
                }
            }
            25
        }
        RowValue::SymbolPalette(x) => {
            x.lend(&mut w);
            27
        }
        RowValue::Dimension(x) => {
            x.lend(&mut w);
            28
        }
        RowValue::Number(x) => {
            bits = x.to_bits();
            29
        }
        RowValue::Vec2(x) => {
            bits = u64::from(x.x.to_bits()) | (u64::from(x.y.to_bits()) << 32);
            31
        }
        RowValue::Transitions(x) => {
            w.transitions(x);
            35
        }
        RowValue::Animations(x) => {
            w.animations(x);
            36
        }
    };
    (
        laser_style::KsRowValue {
            tag,
            payload: id.bit(),
            bits,
        },
        w.0,
    )
}

impl StorageWords {
    fn string(&mut self, s: &Option<String>) {
        self.word(s.is_some().into());
        if let Some(s) = s {
            self.text(s);
        }
    }

    fn offset(&mut self, v: crate::timeline::Offset) {
        use crate::timeline::Offset::*;
        match v {
            Px(x) => self.scalar(0, x),
            Percent(x) => self.scalar(1, x),
        }
    }

    fn lengths(&mut self, v: [crate::gradient::Length; 2]) {
        use crate::gradient::Length::*;
        for item in v {
            match item {
                Px(x) => self.scalar(0, x),
                Percent(x) => self.scalar(1, x),
            }
        }
    }

    fn image(&mut self, image: &crate::gradient::BackgroundImage) {
        use crate::gradient::{Direction::*, GradientKind::*, RadialSize::*};
        self.len(image.layers().len());
        for g in image.layers() {
            self.word(g.repeating.into());
            match g.kind {
                Linear(d) => {
                    self.word(0);
                    match d {
                        Angle(x) => self.scalar(0, x),
                        Corner { right, bottom } => {
                            self.word(1);
                            self.word(right.into());
                            self.word(bottom.into());
                        }
                    }
                }
                Conic { from, at } => {
                    self.scalar(1, from);
                    self.lengths(at);
                }
                Radial { circle, size, at } => {
                    self.word(2);
                    self.word(circle.into());
                    match size {
                        Extent(e) => {
                            self.word(0);
                            self.word(e as u32);
                        }
                        Radii(v) => {
                            self.word(1);
                            self.lengths(v);
                        }
                    }
                    self.lengths(at);
                }
            }
            self.len(g.stops.len());
            for stop in &g.stops {
                stop.color.lend(self);
                self.single(stop.at);
                self.word(stop.unit as u32);
            }
            self.word(g.interpolation.is_some().into());
            if let Some(i) = g.interpolation {
                self.word(i.space as u32);
                self.word(i.hue as u32);
            }
        }
    }

    fn double(&mut self, x: f64) {
        self.0.extend([2, x.to_bits()]);
    }

    fn easing(&mut self, v: &exact_motion::Easing) {
        use exact_motion::Easing::*;
        match v {
            Linear => self.word(0),
            Ease => self.word(1),
            EaseIn => self.word(2),
            EaseOut => self.word(3),
            EaseInOut => self.word(4),
            CubicBezier { x1, y1, x2, y2 } => {
                self.word(5);
                for x in [x1, y1, x2, y2] {
                    self.double(*x);
                }
            }
            Steps { count, position } => {
                self.word(6);
                self.word((*count).into());
                self.word(*position as u32);
            }
            PiecewiseLinear(stops) => {
                self.word(7);
                self.len(stops.len());
                for stop in stops {
                    self.double(stop.input);
                    self.double(stop.output);
                }
            }
        }
    }

    fn transitions(&mut self, ts: &Transitions) {
        use exact_motion::{TimingFunction::*, TransitionProperty::*};
        self.len(ts.0.len());
        for t in &ts.0 {
            match t.property {
                All => self.word(0),
                Property(p) => {
                    self.word(1);
                    self.word(p as u32);
                }
                BorderColor => self.word(2),
            }
            self.double(t.duration);
            self.double(t.delay);
            match &t.timing {
                Easing(e) => {
                    self.word(0);
                    self.easing(e);
                }
                Spring(s) => {
                    self.word(1);
                    self.double(s.stiffness);
                    self.double(s.damping);
                    self.double(s.mass);
                }
            }
        }
    }

    fn animations(&mut self, list: &Animations) {
        self.len(list.0.len());
        for a in &list.0 {
            self.text(&a.name);
            self.double(a.duration);
            self.double(a.delay);
            self.easing(&a.easing);
            self.double(a.iterations);
            self.word(a.direction as u32);
            self.word(a.fill as u32);
            self.word(a.paused.into());
            self.len(a.keyframes.0.len());
            for frame in a.keyframes.0.iter() {
                self.double(frame.offset);
                self.word(frame.easing.is_some().into());
                if let Some(e) = &frame.easing {
                    self.easing(e);
                }
                for fields in [&frame.values, &frame.dark] {
                    self.len(fields.len());
                    for (prop, v) in fields {
                        self.word(*prop as u32);
                        for x in [v.x, v.y, v.z, v.w] {
                            self.double(x);
                        }
                        self.word(v.oklab.into());
                    }
                }
            }
        }
    }
}

// Only rows with equal provenance and a set bit reach this continuation.
// Clip and shape have their own K comparisons over private owner buffers.
fn storage_different(id: StyleId, left: &StyleProps, right: &StyleProps) -> bool {
    let old = left.get(id);
    let new = right.get(id);
    match (&old, &new) {
        (RowValue::ClipPath(a), RowValue::ClipPath(b)) => return a != b,
        (RowValue::ShapeOutside(a), RowValue::ShapeOutside(b)) => return a != b,
        _ => {}
    }
    let (a, lhs) = storage_fields(left, id, &old);
    let (b, rhs) = storage_fields(right, id, &new);
    let mut selected = StyleMask::EMPTY;
    laser_style::ks_storage_set_fields(
        id.bit(),
        &left.mask.words,
        a,
        b,
        &lhs,
        &rhs,
        &mut selected.words,
    )
    .unwrap()
        == 2
}

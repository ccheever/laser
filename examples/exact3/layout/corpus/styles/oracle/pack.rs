fn pack(p: &property::Property, extra: &mut Vec<i32>) -> [i32; 6] {
    use property::*;
    let k = p.kind() as i32;
    let at = extra.len();
    let (tag, a, b) = match p {
        Property::Display(v) => (*v as i32, 0, 0),
        Property::Position(v) => (*v as i32, 0, 0),
        Property::WritingMode(v) => (*v as i32, 0, 0),
        Property::Direction(v) => (*v as i32, 0, 0),
        Property::BoxSizing(v) => (*v as i32, 0, 0),
        Property::Width(v) => size(*v),
        Property::Height(v) => size(*v),
        Property::MinWidth(v) => size(*v),
        Property::MinHeight(v) => size(*v),
        Property::MaxWidth(v) => match v {
            Maximum::None => (0, 0, 0),
            Maximum::Length(e) => extent(*e),
        },
        Property::MaxHeight(v) => match v {
            Maximum::None => (0, 0, 0),
            Maximum::Length(e) => extent(*e),
        },
        Property::MarginTop(v) => length(*v),
        Property::MarginRight(v) => length(*v),
        Property::MarginBottom(v) => length(*v),
        Property::MarginLeft(v) => length(*v),
        Property::PaddingTop(v) => extent(*v),
        Property::PaddingRight(v) => extent(*v),
        Property::PaddingBottom(v) => extent(*v),
        Property::PaddingLeft(v) => extent(*v),
        Property::BorderTop(v) => (0, v.0.into(), 0),
        Property::BorderRight(v) => (0, v.0.into(), 0),
        Property::BorderBottom(v) => (0, v.0.into(), 0),
        Property::BorderLeft(v) => (0, v.0.into(), 0),
        Property::Top(v) => length(*v),
        Property::Right(v) => length(*v),
        Property::Bottom(v) => length(*v),
        Property::Left(v) => length(*v),
        Property::Overflow(v) => (*v as i32, 0, 0),
        Property::OverflowX(v) => (*v as i32, 0, 0),
        Property::OverflowY(v) => (*v as i32, 0, 0),
        Property::Float(v) => (*v as i32, 0, 0),
        Property::Clear(v) => (*v as i32, 0, 0),
        Property::FlexDirection(v) => (*v as i32, 0, 0),
        Property::FlexWrap(v) => (*v as i32, 0, 0),
        Property::FlexGrow(v) => (0, v.0.into(), 0),
        Property::FlexShrink(v) => (0, v.0.into(), 0),
        Property::FlexBasis(v) => size(*v),
        Property::Order(v) => (0, *v, 0),
        Property::JustifyContent(v) => (*v as i32, 0, 0),
        Property::AlignItems(v) => (*v as i32, 0, 0),
        Property::AlignSelf(v) => (*v as i32, 0, 0),
        Property::AlignContent(v) => (*v as i32, 0, 0),
        Property::JustifyItems(v) => justify(*v),
        Property::JustifySelf(v) => match v {
            property::JustifySelf::Auto => (4, 0, 0),
            property::JustifySelf::Justify(j) => justify(*j),
        },
        Property::ColumnGap(v) => extent(*v),
        Property::ColumnCount(v) => (0, v.0.get().into(), 0),
        Property::ColumnWidth(v) => (0, v.get().into(), 0),
        Property::Columns(v) => (
            0,
            v.0.map_or(0, |x| x.get().into()),
            v.1.map_or(0, |x| x.0.get().into()),
        ),
        Property::ColumnFill(v) => (*v as i32, 0, 0),
        Property::ColumnSpan(v) => (*v as i32, 0, 0),
        Property::ColumnRule(v) => (0, v.0.get().into(), 0),
        Property::BreakBefore(v) => (*v as i32, 0, 0),
        Property::BreakAfter(v) => (*v as i32, 0, 0),
        Property::BreakInside(v) => (*v as i32, 0, 0),
        Property::Orphans(v) => (0, v.0.get().into(), 0),
        Property::Widows(v) => (0, v.0.get().into(), 0),
        Property::DecorationBreak(v) => (*v as i32, 0, 0),
        Property::RowGap(v) => extent(*v),
        Property::AspectRatio(v) => (0, v.0.get().into(), v.1.get().into()),
        Property::GridColumns(v) => template(v, extra),
        Property::GridRows(v) => template(v, extra),
        Property::GridAutoColumns(v) => {
            tracks(&v.items(), extra);
            (0, 0, 0)
        }
        Property::GridAutoRows(v) => {
            tracks(&v.items(), extra);
            (0, 0, 0)
        }
        Property::GridAutoFlow(v) => (v.axis as i32, v.packing as i32, 0),
        Property::GridColumnStart(v) => match v {
            Line::Auto => (0, 0, 0),
            Line::Line(n) => (1, n.get().into(), 0),
            Line::Span(n) => (2, n.get().into(), 0),
        },
        Property::GridColumnEnd(v) => match v {
            Line::Auto => (0, 0, 0),
            Line::Line(n) => (1, n.get().into(), 0),
            Line::Span(n) => (2, n.get().into(), 0),
        },
        Property::GridRowStart(v) => match v {
            Line::Auto => (0, 0, 0),
            Line::Line(n) => (1, n.get().into(), 0),
            Line::Span(n) => (2, n.get().into(), 0),
        },
        Property::GridRowEnd(v) => match v {
            Line::Auto => (0, 0, 0),
            Line::Line(n) => (1, n.get().into(), 0),
            Line::Span(n) => (2, n.get().into(), 0),
        },
        Property::Clamp(v) => (0, v.get().into(), 0),
        Property::LegacyClamp(v) => (0, v.get().into(), 0),
        Property::LegacyVertical(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::LegacyBox(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::NamedColumns(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::NamedColumn(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::NamedColumnEnd(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::NamedAreas(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::NamedArea(v) => {
            extra.extend(v.bytes().map(i32::from));
            (0, 0, 0)
        }
        Property::MathWidth(v) => (0, v.0.into(), v.1.into()),
        Property::FontSize(v) => (0, (*v).into(), 0),
        Property::LineHeight(v) => (0, (*v).into(), 0),
        Property::WhiteSpace(v) => (*v as i32, 0, 0),
        Property::TextAlign(v) => (*v as i32, 0, 0),
        Property::OverflowWrap(v) => (*v as i32, 0, 0),
        Property::WordBreak(v) => (*v as i32, 0, 0),
        Property::VerticalAlign(v) => vertical(*v),
        Property::TextWrap(v) => (*v as i32, 0, 0),
    };
    [k, tag, a, b, at as i32, (extra.len() - at) as i32]
}

type Fields = (i32, i32, i32);
macro_rules! quantity {
 ($name:ident,$ty:ident,$($auto:ident)?)=>{
 fn $name(v:property::$ty)->Fields{
    use property::$ty::*;
    match v{$($auto=>(0,0,0),)? Px(n)=>(1,n.into(),0),Units(n)=>(2,n.into(),0),Percent(n)=>(3,n.into(),0)}
 }
}}
quantity!(size, Size, Auto);
quantity!(length, Length, Auto);
quantity!(extent, Extent,);
fn vertical(v: property::Vertical) -> Fields {
    use property::Vertical::*;
    match v {
        Baseline => (0, 0, 0),
        Sub => (1, 0, 0),
        Super => (2, 0, 0),
        Top => (3, 0, 0),
        TextTop => (4, 0, 0),
        Middle => (5, 0, 0),
        Bottom => (6, 0, 0),
        TextBottom => (7, 0, 0),
        Offset(n) => (8, n.into(), 0),
        Percent(n) => (9, n.into(), 0),
    }
}
fn justify(v: property::Justify) -> Fields {
    use property::Justify::*;
    match v {
        Normal => (0, 0, 0),
        Stretch => (1, 0, 0),
        Baseline => (2, 0, 0),
        Position { place, safe } => (3, place as i32, safe.into()),
    }
}
fn floor(v: property::Floor) -> [i32; 2] {
    use property::Floor::*;
    match v {
        Auto => [0, 0],
        MinContent => [1, 0],
        MaxContent => [2, 0],
        Length(e) => [2 + extent(e).0, extent(e).1],
    }
}
fn breadth(v: property::Breadth) -> [i32; 2] {
    use property::Breadth::*;
    match v {
        Floor(f) => floor(f),
        Fraction(n) => [6, n.get().into()],
        #[cfg(test)]
        FractionTenths(n) => [7, n.get().into()],
    }
}
fn tracks(v: &[property::Track], w: &mut Vec<i32>) {
    use property::Track::*;
    for &x in v {
        let (tag, a, b) = match x {
            Breadth(b) => (0, breadth(b), [0, 0]),
            MinMax(f, b) => (1, floor(f), breadth(b)),
            FitContent(e) => (2, floor(property::Floor::Length(e)), [0, 0]),
        };
        w.extend([tag, a[0], a[1], b[0], b[1]]);
    }
}
fn template(t: &property::Template, w: &mut Vec<i32>) -> Fields {
    use property::Template::*;
    match t {
        Tracks(v) => {
            tracks(v, w);
            (0, 0, 0)
        }
        Repeat {
            before,
            count,
            tracks: v,
            after,
        } => {
            w.extend([before.len() as i32, v.items().len() as i32]);
            tracks(before, w);
            tracks(&v.items(), w);
            tracks(after, w);
            (1, count.get().into(), 0)
        }
        AutoRepeat {
            before,
            fit,
            tracks: v,
            after,
        } => {
            w.extend([before.len() as i32, v.items().len() as i32]);
            for &e in before.iter().chain(v.items().iter()).chain(after) {
                w.extend([0, 2 + extent(e).0, extent(e).1, 0, 0]);
            }
            (2, (*fit).into(), 0)
        }
    }
}
#[derive(Default)]
struct Tree {
    nodes: Vec<i32>,
    props: Vec<i32>,
    extra: Vec<i32>,
    text: Vec<u8>,
}
impl Tree {
    fn push(&mut self, n: &document::Node, d: i32) {
        use document::Element::*;
        let (tag, w, h) = match n.element {
            Div => (0, 0, 0),
            Span => (1, 0, 0),
            Button => (2, 0, 0),
            Image([w, h]) => (3, w.get().into(), h.get().into()),
            #[cfg(test)]
            Svg(None) => (4, -1, -1),
            #[cfg(test)]
            Svg(Some([w, h])) => (4, w.into(), h.into()),
            #[cfg(test)]
            EmptyImage => (5, 0, 0),
        };
        self.nodes.extend([
            d,
            tag,
            w,
            h,
            self.props.len() as i32,
            n.properties.len() as i32,
            self.text.len() as i32,
            n.text.len() as i32,
        ]);
        for p in &n.properties {
            self.props.extend(pack(p, &mut self.extra));
        }
        self.text.extend(n.text.bytes());
        for child in &n.children {
            self.push(child, d + 1);
        }
    }
}

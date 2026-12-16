// Typed views have to remain borrowable for &str, &[Item] and iter().
// K supplies every append and the source, style, kind and UTF-16 rows.
struct Collector(alloc::rc::Rc<core::cell::RefCell<paragraph_k::store::host::Session>>);

impl Default for Collector {
    fn default() -> Self {
        let mut session = paragraph_k::store::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(alloc::rc::Rc::new(core::cell::RefCell::new(session)))
    }
}

impl Clone for Items {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        if let Some(arena) = &self.releases {
            copy.attach_releases(arena.clone());
        }
        for row in self.iter() {
            if row.kind == ItemKind::Text {
                copy.push_text(&self.text[row.bytes.clone()], row.source.start, row.style);
            } else {
                copy.push(row.kind.clone(), row.source.clone(), row.style);
            }
        }
        copy
    }
}

impl Items {
    pub(crate) fn descriptor(&self, i: usize, item: &Item, styles: &[TextStyle]) -> [u32;10] {
        let mode = styles.get(item.style).map_or(u32::MAX, |s| s.white_space as u32);
        let mut row = [0;10];
        assert!(self.collector.0.borrow_mut().descriptor(
            0, i.try_into().unwrap(), mode, &mut row,
        ).unwrap());
        row
    }

    pub(crate) fn projected_item(&self, i: u32) -> &Item {
        let page = self.collector.0.borrow_mut().page(0, i).unwrap();
        let offset = self.collector.0.borrow_mut().position(0, i).unwrap();
        &self.items()[page as usize * 256 + offset as usize]
    }
}

use exact_layout::{AuthoredPercentage, CalcId, LengthValue, SizeKeyword};

fn encode_alignment(a: VerticalAlign) -> (u32, u32, Option<AuthoredPercentage>) {
    use VerticalAlign::*;
    use LengthValue::*;
    let tag = match a {
        Baseline => 0, Sub => 1, Super => 2, Top => 3, TextTop => 4,
        Middle => 5, Bottom => 6, TextBottom => 7, Length(Auto) => 8,
        Length(Px(x)) => return (9,x.to_bits(),None),
        Length(Percent(x)) => return (10,x.to_bits(),None),
        Length(AuthoredPercent(p)) => return (11,0,Some(p)),
        Length(Calc(id)) => return (12,id.0,None),
        Length(Keyword(k)) => return (13,k as u32,None),
    };
    (tag,0,None)
}

fn decode_alignment(d: &[u32;10], authored: Option<AuthoredPercentage>) -> VerticalAlign {
    use VerticalAlign::*;
    use LengthValue::*;
    use SizeKeyword::*;
    match d[8] {
        0 => Baseline, 1 => Sub, 2 => Super, 3 => Top, 4 => TextTop,
        5 => Middle, 6 => Bottom, 7 => TextBottom, 8 => Length(Auto),
        9 => Length(Px(f32::from_bits(d[9]))),
        10 => Length(Percent(f32::from_bits(d[9]))),
        11 => Length(AuthoredPercent(authored.unwrap())),
        12 => Length(Calc(CalcId(d[9]))),
        13 => Length(Keyword([MinContent,MaxContent,FitContent,Stretch,Content][d[9] as usize])),
        _ => unreachable!(),
    }
}

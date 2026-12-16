use exact_kernel_style::{
    mono_text::{FromStyleRows, Markup, Paragraph, TextStyle},
    Direction, LineHeight, StyleId, StyleMask, StyleProps, TextAlign,
};

fn main() {
    let mut text_mask = StyleMask::EMPTY;
    let mut mask = StyleMask::EMPTY;
    for i in 0..36 {
        let mut own = StyleProps::default();
        own.font_size = 10.25;
        own.font_weight = 300;
        own.line_height = LineHeight::Number(1.5);
        own.direction = Direction::Ltr;
        own.text_align = TextAlign::Left;
        let mut parent = StyleProps::default();
        parent.font_size = 16.5;
        parent.font_weight = 600;
        parent.line_height = match i / 12 {
            0 => LineHeight::Normal,
            1 => LineHeight::Length(0.0),
            _ => LineHeight::Number(1.25),
        };
        parent.direction = if i % 12 >= 6 {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        parent.text_align = TextAlign::ALL[i % 6];
        let mut last = StyleProps::default();
        last.font_size = 23.5;
        last.font_weight = 800;
        let mut a = StyleMask::EMPTY;
        for id in [
            StyleId::FontSize,
            StyleId::FontWeight,
            StyleId::LineHeight,
            StyleId::Direction,
            StyleId::TextAlign,
        ] {
            a.set(id);
        }
        let mut b = StyleMask::EMPTY;
        if i % 2 == 1 {
            b.set(StyleId::FontSize);
        }
        if i % 3 == 1 {
            b.set(StyleId::FontWeight);
        }
        let t = TextStyle::from_rows(&own, |requested, take| {
            text_mask = requested;
            take(&parent, a);
            take(&last, b);
        });
        let p = Paragraph::from_rows(&own, |requested, take| {
            mask = requested;
            take(&parent, a);
            take(&last, b);
        });
        assert_eq!(p.strut, t);
        assert!(!t.bold_text && matches!(p.markup, Markup::None));
        assert_eq!(TextStyle::from_style(&own).line_height, Some(15.375));
        let mut words = vec![
            i as u8,
            p.direction as u8,
            p.text_align as u8,
            u8::from(t.line_height.is_some()),
        ];
        for n in [
            t.font_size.to_bits(),
            u32::from(t.font_weight),
            t.line_height.unwrap_or(0.0).to_bits(),
        ] {
            words.extend(n.to_le_bytes());
        }
        for m in [text_mask, mask, a, b] {
            for w in m.words {
                words.extend(w.to_le_bytes());
            }
        }
        for w in words {
            print!("{w:02x}")
        }
        println!();
    }
}

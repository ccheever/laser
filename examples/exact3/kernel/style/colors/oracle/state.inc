use exact_kernel_style::{
    style::{profiled as p, wide as w},
    svg::{Paint, PaintFallback},
    Color, ColorValue,
};
use w::{Colors, Settle};
fn main() {
    let mut seed = 0x3513a47bu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let mut guards = Vec::new();
    let mut keep = None;
    let holder = w::Holder::new();
    let mut captured = w::Values::default();
    let mut last = 0;
    let mut mark = w::WideMark::default();
    for i in 0..16384 {
        let j = next();
        let id = (j >> 16) as u16;
        if j % 7 == 0 && guards.len() < 8 {
            let src = format!("{}.icc", j % 11);
            guards.push(p::declarations([
                ("--x", src.as_str(), "auto"),
                ("--x", "other", ""),
            ]));
        } else if j % 5 == 0 && !guards.is_empty() {
            let at = next() as usize % guards.len();
            drop(guards.remove(at));
        }
        let profile = p::parse_profiled(&format!("color(--x {} / .5)", j % 29));
        let resolved = match profile {
            Some(ColorValue::Profiled(key)) => p::profiled(key),
            _ => None,
        };
        let batch = (i % 17 == 0).then(w::Batch::open);
        let value = w::parse_wide(&format!("color(srgb {i}.25 0 0)")).unwrap();
        let ColorValue::Wide(key) = value else {
            panic!()
        };
        let mut paints = [
            None,
            Some(Paint::Url("x".into(), PaintFallback::Color(value))),
            Some(Paint::Color(ColorValue::Fixed(Color::BLACK))),
        ];
        if i % 11 == 0 {
            mark = w::WideMark::default()
        }
        mark.slot(id);
        paints.colors(&mut mark);
        if j % 13 == 0 {
            keep = Some(w::Keep::of(|m| m.union(&mark)).clone())
        }
        if i % 9 == 0 {
            holder.publish(mark.clone())
        }
        paints.settle();
        if j % 23 == 0 || i == 0 {
            captured = w::Values::of([value, ColorValue::Fixed(Color::BLACK), value]);
            last = key;
            assert!(std::sync::Arc::ptr_eq(
                &captured.get(key).unwrap(),
                &w::wide(key).unwrap()
            ));
        }
        let slots = mark.slots();
        let written = captured.get(last).unwrap();
        println!(
            "{i} {j} {profile:?} {:?} {value:?} {:?} {:?} {slots:?} {} {} {}",
            resolved
                .as_ref()
                .map(|p| (&p.source, &p.text, p.alpha.to_bits())),
            paints[1],
            written.text,
            written.light.c[0].to_bits(),
            w::used(),
            w::refusals()
        );
        drop(batch);
    }
    drop(keep);
}

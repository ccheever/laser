use exact_painted::{Accessible, Clip, Drawing, Read};
mod lines {
    include!(concat!(env!("PAINT_ORACLE"), "/adapter/lines.rs"));
}
fn lit(s: &[u8]) -> String {
    let mut b = String::from("b\"");
    for x in s {
        b.push_str(&format!("\\x{x:02x}"))
    }
    b + "\""
}
fn main() {
    let mut r = Read {
        revision: 1,
        accessibility: vec![],
        covered: vec![6, 0, u32::MAX],
        owned: vec![(5, 1), (u32::MAX, 0)],
        display: vec![],
    };
    let mut seed = 17u32;
    for i in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let clip = match seed >> 30 {
            0 => Clip::Unspecified,
            1 => Clip::Rectangle((1., 2., 3., 4.)),
            _ => Clip::Unclipped,
        };
        let d = Drawing {
            node: seed,
            rectangle: (1., 2., 3., 4.),
            paint: None,
            font: None,
            colour: None,
            heading: None,
            text: Some("é".into()),
            drawn_by_role: None,
            clip,
        };
        r.display = vec![d.clone(); i];
        let tags = vec![
            match clip {
                Clip::Unspecified => 0,
                Clip::Unclipped => 1,
                _ => 2,
            };
            i
        ];
        println!(
            "pub fn test_painted_clip_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn painted_clips({})=={}",
            lit(&tags),
            r.require_clips().is_ok()
        );
        let msg = r.require_clips().err().unwrap_or_default();
        println!(
            "pub fn test_painted_refusal_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 128]=fixed_new()\n\tlet n=painted_require(tags: {}, edit dst: dst.as_mut_slice())\n\tif n!={}: return false\n\tlet s=dst.as_slice()\n\treturn base_compare(a: s.take({}), b: {})==0",
            lit(&tags),
            msg.len(),
            msg.len(),
            lit(msg.as_bytes())
        );
    }
    r.display.truncate(1);
    r.accessibility.push(Accessible {
        node: 1,
        role: exact_scene::Role::Button,
        level: Some(3),
        name: "".into(),
        platform_name: true,
        frame: (1., 2., 3., 4.),
        takes_input: false,
        reachable: true,
        children: vec![],
    });
    let display = r.display_text();
    let access = r.accessibility_text();
    let mut iter = display.split_inclusive('\n');
    let mut emit = |kind, depth, platform, fields: &[u8]| {
        let want = if kind == 0 {
            access.as_str()
        } else {
            iter.next().unwrap()
        };
        println!(
            "pub fn test_painted_line_{kind}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8, 1024]=fixed_new()\n\tlet n=painted_line(kind: {kind}, depth: {depth}, platform: {platform}, fields: {}, edit dst: buf.as_mut_slice())\n\tif n!={}: return false\n\tlet s=buf.as_slice()\n\treturn base_compare(a: s.take({}), b: {})==0",
            lit(fields),
            want.len(),
            want.len(),
            lit(want.as_bytes())
        );
    };
    lines::access(&r.accessibility, 0, &mut emit);
    lines::display(&r, &mut emit);
}

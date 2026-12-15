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
    catalogue();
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
    let buf = lines::pack(&r, true);
    emit(0, 0, buf[1] != 0, &buf[6..buf.len() - 1]);
    lines::display(&r, &mut emit);

    let leaf = r.accessibility[0].clone();
    r.accessibility[0].children = vec![leaf.clone(), leaf.clone()];
    r.accessibility[0].children[0].children.push(leaf.clone());
    r.accessibility.push(leaf);
    for (tree, want) in [(true, r.accessibility_text()), (false, r.display_text())] {
        let data = lines::pack(&r, tree);
        println!(
            "pub fn test_painted_full_{tree}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 2048]=fixed_new()\n\tlet src={}\n\tif painted_text(access: {tree}, src:, edit dst: dst.as_mut_slice().take_mut(1))!= -1: return false\n\tlet n=painted_text(access: {tree}, src:, edit dst: dst.as_mut_slice())\n\treturn n=={} and base_compare(a: dst.as_slice().take({}), b: {})==0",
            lit(&data),
            want.len(),
            want.len(),
            lit(want.as_bytes())
        );
    }

    for i in 0..3 {
        r.covered.clear();
        r.owned.clear();
        let d = &mut r.display[0];
        d.clip = [
            Clip::Unspecified,
            Clip::Unclipped,
            Clip::Rectangle((-0., 0.5, 1.0, 2.0)),
        ][i];
        d.rectangle = [
            (1e-5, 1e-4, 1e16, 1e15),
            (f32::MIN_POSITIVE, f32::MAX, -0., 1.25),
            (0., 1., 2., 3.),
        ][i];
        d.text = [None, Some("".into()), Some("a\n\u{301}\0\"é".into())][i].clone();
        if i == 2 {
            d.font = Some(exact_scene::Font::new(9, 13.5));
            d.paint = Some(exact_scene::Paint {
                node: 9,
                background_light: 2,
                top: 1.0,
                bottom_left_y: 3.25,
                ..Default::default()
            });
            d.colour = Some(exact_scene::TextColour::new(9, 12, 0xffffffff));
            d.drawn_by_role = Some(exact_painted::RoleDrawing {
                role: exact_scene::Role::GraphicsObject,
                flags: 33,
            });
        }
        let want = r.display_text();
        lines::display(&r, &mut |kind, _, _, fields| {
            if kind == 1 {
                println!(
                    "pub fn test_painted_typed_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8, 2048]=fixed_new()\n\tlet n=painted_line(kind: 1, depth: 0, platform: false, fields: {}, edit dst: buf.as_mut_slice())\n\tif n!={}: return false\n\tlet view=buf.as_slice()\n\treturn base_compare(a: view.take({}), b: {})==0",
                    lit(fields),
                    want.len(),
                    want.len(),
                    lit(want.as_bytes())
                );
            }
        });
    }
}

fn catalogue() {
    use exact_scene::{ColourRole, ColourRoles, Kind, Role};
    let kinds: Vec<_> = (0..).map_while(Kind::of).collect();
    let roles: Vec<_> = (0..).map_while(Role::of).collect();
    for (name, tab, bytes) in [
        (
            "roles",
            "PAINTED_ROLES",
            kinds.iter().map(|v| v.role() as u8).collect::<Vec<_>>(),
        ),
        (
            "controls",
            "PAINTED_CONTROL",
            kinds.iter().map(|v| v.drawn_by_role() as u8).collect(),
        ),
        (
            "content",
            "PAINTED_CONTENT",
            roles.iter().map(|v| v.from_content() as u8).collect(),
        ),
    ] {
        println!(
            "pub fn test_painted_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn base_compare(a: {tab}, b: {})==0",
            lit(&bytes)
        );
    }
    for (index, role) in (1..).map_while(ColourRole::of).enumerate() {
        let mut fields = [ColourRole::None; 8];
        fields[index % 8] = role;
        let [
            background,
            top,
            right,
            bottom,
            left,
            text,
            tint,
            symbol_tint,
        ] = fields;
        let item = ColourRoles {
            node: u32::MAX,
            background,
            top,
            right,
            bottom,
            left,
            text,
            tint,
            symbol_tint,
            inset: 0,
        };
        let mut row = item.node.to_le_bytes().to_vec();
        for field in fields {
            row.extend((field as u32).to_le_bytes())
        }
        let want = item.refusal("painted").unwrap();
        println!(
            "pub fn test_painted_colour_{index}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 256]=fixed_new()\n\tlet result=painted_colours(colour: {}, edit dst: dst.as_mut_slice())\n\treturn result== -{} and base_compare(a: dst.as_slice().take({}), b: {})==0",
            lit(&row),
            want.len() + 2,
            want.len(),
            lit(want.as_bytes())
        );
    }
}

use crate::{assets, img_dims, media, plan::Plan};
use sha2::{Digest, Sha256};
use std::io::Write;

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn web_images_vectors() {
    let mut dst = std::fs::File::create(std::env::var("VECTORS").unwrap()).unwrap();
    let mut record = |op: u32, flags: u32, s: &[u8], t: &[u8], words: &[u32], answer: &str| {
        let wire: Vec<_> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
        writeln!(
            dst,
            "{op}\t{flags}\t{}\t{}\t{}\t{}",
            hex(s),
            hex(t),
            hex(&wire),
            if op==13 && answer.is_empty() { "-".into() } else { hex(answer.as_bytes()) }
        )
        .unwrap();
    };
    let compiled = contract::compile(GEOMETRY).unwrap();
    let mut plan = Plan::new(&compiled);
    plan.facts.asset_dims = std::rc::Rc::new([("assets/photo.png".into(), (1200, 800))].into());
    for (site, node) in plan.view_nodes() {
        let mut words = vec![];
        let mut src = String::new();
        for bid in node.bindings.iter() {
            let b = plan.binding(bid);
            words.extend([
                b.kind as u32,
                b.id as u32,
                exact_plan::bytecode::is_literal(&plan, plan.code(b.expr)) as u32,
            ]);
            if b.kind == exact_plan::BindingKind::Prop && b.id == 1 {
                if let Ok(crate::lowering::Body {
                    value: crate::lowering::Expr::Text(s),
                    ..
                }) = crate::lowering::lower(&plan, b.expr)
                {
                    src = s;
                }
            }
        }
        for tag in ["img", "div"] {
            for (mode, answer) in [
                img_dims::auto_css(&plan, site, tag).to_owned(),
                img_dims::html_attrs(&plan, site, tag),
                img_dims::js_attrs(&plan, site, tag),
            ]
            .into_iter()
            .enumerate()
            {
                record(
                    0,
                    mode as u32,
                    tag.as_bytes(),
                    src.as_bytes(),
                    &words,
                    &answer,
                );
            }
        }
    }
    for flags in 0..8 {
        record(
            1,
            flags,
            b"",
            b"",
            &[],
            media::after_patch(flags & 1 != 0, flags & 2 != 0, flags & 4 != 0),
        );
    }
    let anchor = "addEventListener('pagehide',event=>{if(event.persisted)return;hidden=true;";
    for flags in 0..16 {
        let on = flags & 4 != 0;
        plan.facts.media = media::Media { enabled: on };
        crate::world::set_image_test_flags(&mut plan.facts.worlds, flags);
        plan.facts.modules.views.clear();
        if flags & 8 != 0 {
            plan.facts
                .modules
                .views
                .insert("view".into(), Default::default());
        }
        let mut hooks = String::new();
        media::push_adopt_hooks(&plan, &mut hooks);
        record(2, flags, b"", b"", &[], &hooks);
        record(3, flags, b"", b"", &[], &media::retire_surface_hooks(&plan));
        if flags & 11 == 0 {
            record(4, flags, b"", b"", &[], &media::runtime(&plan));
            for input in [
                "".into(),
                anchor.into(),
                format!("a{anchor}b"),
                anchor.repeat(2),
            ] {
                let result = media::wire(&plan, input.clone());
                record(
                    5,
                    flags + 16 * (result.is_err() as u32),
                    input.as_bytes(),
                    b"",
                    &[],
                    &result.unwrap_or_else(|e| e),
                );
            }
        }
    }
    plan.facts.asset_urls = std::rc::Rc::new(
        [(
            "assets/hero.svg".into(),
            "assets/hero.abcdef123456.svg".into(),
        )]
        .into(),
    );
    for name in [
        "",
        "a",
        "a/b.c",
        ".dot",
        "..x",
        "a.",
        "a.b.c",
        "x.d/y",
        "x.d/.y",
        "assets/",
        "assets/hello world.png",
        "/assets/hero.svg",
        "assets/hero.svg?x#f",
        "/assets/hero.svg#f?x",
        "//assets/hero.svg",
        "https://x",
        "assets/../x",
        "assets/.",
        "assets//file",
        "assets/🎨.png",
        "/hero.png",
        "assets/hero.svg",
    ] {
        for digest in ["", "1", "123456789012", "1234567890123"] {
            record(
                6,
                0,
                name.as_bytes(),
                digest.as_bytes(),
                &[],
                &assets::hashed_path(name, digest),
            );
        }
        record(7, 0, name.as_bytes(), b"", &[], &assets::url(name));
        record(
            8,
            0,
            name.as_bytes(),
            b"",
            &[],
            &assets::url_for(&plan, name),
        );
    }
    for n in [0, 1, 16, 55, 56, 63, 64, 65, 127, 128, 255, 256, 1025] {
        let data: Vec<_> = (0..n).map(|i| (i * 37) as u8).collect();
        record(
            9,
            0,
            &data,
            b"",
            &[],
            &format!("{:x}", Sha256::digest(&data)),
        );
    }
    for s in ["", "x", "<!--a-->", "\u{2028}\u{2029}", "€\u{20a9}\u{202a}", "©", "xx-->", "😎\0\t'\n"] {
        record(12,0,s.as_bytes(),b"",&[],&crate::resource::quote(s));
    }
    let dynamic=VIDEO.replace("src=\"assets/clip.mp4\"","src=(paused ? \"assets/a\" : \"assets/b\") currentTime=current");
    for (s, kind) in [(GEOMETRY, 0), (VIDEO, 1), (&dynamic,1)] {
        let p = contract::compile(s).unwrap();
        let mut plan = Plan::new(&p);
        let tags: Vec<u8> = p.nodes.iter().map(|x| x.node_type).collect();
        plan.facts.media = media::Media::detect(&p);
        assert_eq!(plan.facts.media.enabled(), kind == 1);
        record(
            10,
            kind,
            &tags,
            b"",
            &[],
            if plan.facts.media.enabled() { "1" } else { "0" },
        );
        for (_, node) in plan.view_nodes() {
            if node.node_type != 12 {
                continue;
            }
            let mut values = String::new();
            let mut inputs = Vec::new();
            for id in node.bindings.iter() {
                let b = plan.binding(id);
                let value =
                    crate::expr::lower(&plan, b.expr, &Default::default()).unwrap_or_default();
                inputs.extend([b.kind as u32, b.id as u32, value.len() as u32]);
                values.push_str(&value);
            }
            record(
                11,
                node.node_type as u32,
                values.as_bytes(),
                b"",
                &inputs,
                &media::row_field(&plan, &node, &Default::default()).unwrap(),
            );
        }
    }
    axes(record);
}

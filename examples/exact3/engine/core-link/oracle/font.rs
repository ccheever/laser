use super::{link, projection::*};
use exact_plan::*;

fn emit(p: &Plan) {
    let q = font_rows(p);
    let answer = link::serialize_custom_font_stacks(p);
    println!("{}", serde_json::json!(["font", q.a, q.text, answer]));
}
pub fn cases() {
    let mut p = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    p.stacks.clear();
    p.stack_members.clear();
    p.families.clear();
    p.faces.clear();
    emit(&p);
    for len in [1, 40, 200] {
        let plain = super::plain_font::plan(len);
        emit(&plain);
    }
    let mut string = |s: &str| {
        let id = StrId(p.strings.len() as u32);
        p.strings.push(s);
        id
    };
    let empty = string("");
    let name = string("a\"b\\c\n\r\t\u{0}\u{8}\u{c}\u{1f}É漢");
    let other = string("Other");
    let file = string("📁/type.ttf");
    for (i, source) in [empty, file, name].into_iter().enumerate() {
        p.faces.push(FacesRow {
            source,
            weight: 100 + i as u16,
            weight_max: 65535,
            stretch_min: 0,
            stretch_max: 100,
            italic: i == 1,
        });
    }
    for (nm, start, len) in [
        (empty, 0, 3),
        (name, 0, 1),
        (other, 0, 0),
        (name, 0, 3),
        (other, 1, 1),
    ] {
        p.families.push(FamiliesRow {
            name: nm,
            faces: FacesRange { start, len },
        });
        emit(&p);
    }
    for family in [None, Some(FamiliesId(0)), Some(FamiliesId(1))] {
        p.stack_members.push(StackMembersRow {
            kind: StackMemberKind::Family,
            family,
        });
    }
    for kind in StackMemberKind::ALL.into_iter().skip(1) {
        p.stack_members.push(StackMembersRow { kind, family: None });
    }
    p.stacks.resize(
        8,
        StacksRow {
            members: StackMembersRange { start: 2, len: 1 },
        },
    );
    emit(&p);
    for (start, len) in [(0, 11), (0, 2), (2, 1), (4, 2)] {
        p.stacks.push(StacksRow {
            members: StackMembersRange { start, len },
        });
        emit(&p);
    }
    p.families.iter_mut().for_each(|f| f.faces.len = 0);
    emit(&p);
    for (typ, prop, tag) in [
        (8, 15, "select"),
        (12, 33, "audio"),
        (12, 33, "video"),
        (8, 15, "other"),
        (8, 33, "select"),
        (1, 15, "select"),
    ] {
        let mut p =
            contract::compile(&format!("component App\n  view\n    text \"{tag}\"\n")).unwrap();
        p.nodes.to_mut()[0].node_type = typ;
        for b in p.bindings.to_mut() {
            b.kind = BindingKind::Prop;
            b.id = prop;
        }
        for kind in [BindingKind::Prop, BindingKind::Style] {
            for b in p.bindings.to_mut() {
                b.kind = kind;
            }
            let q = Query::tier2(&p, &Default::default());
            println!(
                "{}",
                serde_json::json!([
                    "tags",
                    q.a,
                    q.text,
                    link::plan_uses_select(&p),
                    link::plan_uses_video(&p)
                ])
            );
        }
    }
}

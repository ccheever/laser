use super::*;
use exact_core::{layout_seam::LayoutKind, scene_delta::columns::Kind, style_ir::StylePropId};

pub(super) fn view(list: &List, child: Child, children: Vec<Node<Value>>) -> Node<Value> {
    let (space, index, height) = match child {
        Child::Row(i) => (false, i, 0),
        Child::Space(i, h) => (true, i, h.to_bits()),
    };
    let mut words = [0; 34];
    let mut text = [0; 32];
    assert_eq!(
        abi::cp_windows_view(
            space,
            index.try_into().unwrap(),
            list.len().try_into().unwrap(),
            children.len().try_into().unwrap(),
            height,
            &mut words,
            &mut text
        )
        .unwrap(),
        0
    );
    let mut fields = Vec::with_capacity(words[3] as usize);
    for row in words[4..4 + words[3] as usize * 3].chunks_exact(3) {
        let id = row[0] as u16;
        let field = match (row[0] >> 16) & 255 {
            1 => Field::Style(StylePropId(id), true),
            2 => Field::Column(
                id,
                [Kind::Str, Kind::Bool, Kind::Int, Kind::Float][(row[0] >> 24) as usize],
            ),
            3 => Field::Role,
            _ => unreachable!(),
        };
        let v = row[2] as usize;
        let value = match row[1] {
            0 => Value::Number(f64::from_bits(row[2])),
            1 => Value::Bool(v != 0),
            2 => Value::str(core::str::from_utf8(&text[v >> 8..v & 255]).unwrap()),
            3 => Value::str(&list.row(v).identity),
            _ => unreachable!(),
        };
        fields.push((field, Some(value)));
    }
    assert_eq!(words[2] as usize, children.len());
    Node {
        row: exact_core_regions::Row {
            key: list.key(child),
            text: None,
            test_id: None,
        },
        declaration: words[0] as u32,
        kind: match words[1] {
            0 => LayoutKind::Container,
            _ => unreachable!(),
        },
        fields,
        children,
    }
}

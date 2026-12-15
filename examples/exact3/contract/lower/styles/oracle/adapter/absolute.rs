use contract_syntax::{Attr, Expr, Node};

pub fn field(bytes: &mut Vec<u8>, value: &str) {
    bytes.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    bytes.extend(value.as_bytes());
}

pub fn view(nodes: &[Node], class_rows: impl Fn(&[Attr]) -> Vec<Attr>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for node in Node::walk(nodes) {
        match node {
            Node::Element { tag, attrs, .. } => {
                bytes.push(1);
                field(&mut bytes, tag);
                for a in attrs.iter().chain(&class_rows(attrs)) {
                    if let Expr::Str(text, _) = &a.value {
                        bytes.push(2);
                        field(&mut bytes, &a.name);
                        field(&mut bytes, text);
                    } else {
                        bytes.push(3);
                        field(&mut bytes, &a.name);
                    }
                }
            }
            Node::Use { name, .. } => {
                bytes.push(4);
                field(&mut bytes, name);
            }
            Node::Children { .. } => bytes.push(5),
            _ => {}
        }
    }
    bytes
}

pub(crate) fn absolute(cx: &crate::Lowerer<'_>, nodes: &[Node]) -> bool {
    let mut names = vec![];
    let mut bodies = vec![];
    for ((name, _), def) in &cx.components.defs {
        field(&mut names, name);
        bodies.push(def.component.view.as_slice());
    }
    let mut seen = vec![0; bodies.len()];
    let mut input = nodes;
    loop {
        let events = view(input, |attrs| {
            cx.class_rows(attrs)
                .ok()
                .flatten()
                .map(|(_, rows)| rows)
                .unwrap_or_default()
        });
        let next = cl_ffi::cl_styles_absolute(&events, &names, &mut seen).unwrap();
        crate::tags::record("class_absolute");
        match next {
            0 => return false,
            1 => return true,
            u32::MAX => panic!("invalid absolute projection"),
            index => input = bodies[(index - 2) as usize],
        }
    }
}

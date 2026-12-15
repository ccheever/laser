use crate::lc as k;
use crate::{document, property};

pub fn render(n: &document::Node, shell: bool, calc: bool) -> String {
    let mut t = Tree::default();
    t.push(n, 0);
    let mut stack = vec![0; t.nodes.len() / 8];
    let mut bytes = vec![0; t.text.len() + t.nodes.len() * 16 + t.props.len() * 8 + 128];
    loop {
        match k::lc_document_browser_html_as(
            &t.nodes, &t.props, &t.extra, &t.text, shell, calc, &mut stack, &mut bytes,
        )
        .unwrap()
        {
            -1 => bytes.resize(bytes.len().checked_mul(2).unwrap(), 0),
            -2 => panic!("an image is a leaf"),
            used => {
                bytes.truncate(used.try_into().unwrap());
                return String::from_utf8(bytes).unwrap();
            }
        }
    }
}

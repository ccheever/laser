use contract_syntax::{Expr, Node};
pub fn rows(nodes: &[Node], owners: bool) -> (Vec<u32>, String) {
    let mut p = vec![owners as u32, nodes.len() as u32];
    p.resize(2 + 6 * nodes.len(), 0);
    let mut a = String::new();
    let mut name = |s: &str| {
        let start = a.len();
        a.push_str(s);
        [start as u32, s.len() as u32]
    };
    for (i, node) in nodes.iter().enumerate() {
        let r = 2 + i * 6;
        p[r + 5] = p.len() as u32;
        p[r] = match node {
            Node::Element {
                tag,
                positional,
                attrs,
                ..
            } => {
                p[r + 1..r + 3].copy_from_slice(&name(tag));
                p[r + 3] = positional.len() as u32;
                p[r + 4] = attrs.len() as u32;
                for x in positional {
                    match x {
                        Expr::Ident(n, _) => {
                            p.push(13);
                            p.extend(name(n))
                        }
                        Expr::Str(n, _) => {
                            p.push(1);
                            p.extend(name(n))
                        }
                        _ => p.extend([0; 3]),
                    }
                }
                for attr in attrs {
                    p.push(0);
                    p.extend(name(&attr.name))
                }
                1
            }
            Node::Use { args, .. } => {
                p[r + 4] = args.len() as u32;
                2
            }
            Node::When { .. } => 3,
            Node::Each { .. } => 4,
            Node::Match { .. } => 5,
            Node::MatchArms { .. } => 6,
            Node::Let { .. } => 7,
            Node::WithStyle { .. } => 8,
            Node::Section { .. } => 9,
            Node::Children { .. } | Node::Empty(_) | Node::Hole(_) | Node::Slot { .. } => 0,
        };
    }
    (p, a)
}

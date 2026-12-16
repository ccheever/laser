// A queue converts child lists into contiguous sibling groups. It carries
// neither lowering order nor subtree ends. Empty real arms remain in it.
fn design_forest(nodes: &[Node]) -> (Vec<u32>, Vec<Option<&Node>>) {
    enum Item<'a> { List(&'a [Node]), One(&'a Node) }
    let mut queue = std::collections::VecDeque::from([Item::List(nodes)]);
    let mut cells = Vec::new();
    let mut ids = Vec::new();
    while let Some(item) = queue.pop_front() {
        match item {
            Item::List(list) => {
                cells.extend([13, u32::try_from(list.len()).unwrap()]);
                ids.push(None);
                queue.extend(list.iter().map(Item::One));
            }
            Item::One(node) => {
                let (kind,width) = match node {
                    Node::Element{..} => (0,1),
                    Node::Use{..} => (1,1),
                    Node::Children{..} => (2,0),
                    Node::When{..} => (3,2),
                    Node::Each{..} => (4,1),
                    Node::Match{..} => (5,2),
                    Node::MatchArms{arms,..} => (6,arms.len()),
                    Node::Empty(_) => (7,0),
                    Node::Hole(_) => (8,0),
                    Node::Let{..} => (9,1),
                    Node::WithStyle{..} => (10,1),
                    Node::Section{..} => (11,1),
                    Node::Slot{..} => (12,0),
                };
                cells.extend([kind,u32::try_from(width).unwrap()]);
                ids.push(Some(node));
                queue.extend(node.child_lists().take(width).map(Item::List));
            }
        }
    }
    (cells,ids)
}

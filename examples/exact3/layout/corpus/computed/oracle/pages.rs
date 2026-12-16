// The directory owns the frozen K buffers and immutable typed loans.
// Global row IDs are the indices of a breadth-first input tape.
struct DocumentPage<'a> {
    rows: Vec<u32>,
    links: Vec<u32>,
    properties: Vec<&'a Property>,
    handles: Vec<u32>,
}

pub(super) fn tree_pages(document: &Node, page_size: usize) -> Vec<Vec<String>> {
    let mut nodes = vec![document];
    let mut pages = Vec::new();
    let mut bases = [0u32; 3];
    let mut start = 0;
    while start < nodes.len() {
        let mut counts = Vec::new();
        let mut ends = Vec::new();
        let mut kinds = Vec::new();
        let mut properties = Vec::new();
        let mut edges = 0;
        while counts.len() < page_size && start + counts.len() < nodes.len() {
            let node = nodes[start + counts.len()];
            // Never truncate a typed input to the frozen page ID or arena budget.
            if nodes.len() + node.children.len() > u32::MAX as usize
                || edges + node.children.len() > u32::MAX as usize / 4
                || kinds.len() + node.properties.len() > u32::MAX as usize / 24
            {
                return tree_parts(document);
            }
            nodes.extend(node.children.iter());
            counts.push(node.children.len() as u32);
            edges += node.children.len();
            properties.extend(node.properties.iter());
            kinds.extend(node.properties.iter().map(|p| p.kind() as u32));
            ends.push(kinds.len() as u32);
        }
        let mut rows = vec![0; counts.len() * 9];
        let mut handles = vec![0; kinds.len()];
        let n = k::lc_observe_page(
            &counts,
            &ends,
            &kinds,
            edges as u32,
            &mut bases,
            &mut rows,
            &mut handles,
        )
        .unwrap();
        if n == -3 {
            return tree_parts(document);
        }
        pages.push(DocumentPage {
            rows,
            links: vec![0; usize::try_from(n).unwrap()],
            properties,
            handles,
        });
        start += counts.len();
    }
    let published = bases[0];
    for page in &mut pages {
        let size = k::lc_observe_page_links(published, &page.rows, &mut page.links).unwrap();
        assert_eq!(size, page.links.len() as i64);
    }
    let root = viewport().computed(Default::default(), &TextStyle::default(), Display::Block);
    let mut styles = vec![None; nodes.len()];
    let mut output = Vec::new();
    let mut state = [0, u32::MAX, 0, 0];
    let mut request = [0; 4];
    loop {
        // ID MAX asks for completion, which needs no further page loan.
        let page = &mut pages[if state[0] == u32::MAX {
            0
        } else {
            state[0] as usize / page_size
        }];
        match k::lc_observe_page_step(
            published,
            &page.links,
            &mut page.rows,
            &mut state,
            &mut request,
        )
        .unwrap()
        {
            0 => continue,
            1 => {
                let [id, parent, first, n] = request;
                let (parent, text) = if parent == u32::MAX {
                    &root
                } else {
                    styles[parent as usize].as_ref().unwrap()
                };
                // Node::computed reads only the element and typed declarations.
                let node = Node {
                    element: nodes[id as usize].element,
                    properties: page.handles[first as usize..][..n as usize]
                        .iter()
                        .map(|&i| page.properties[i as usize].clone())
                        .collect(),
                    ..Node::default()
                };
                let (b, t) = node.computed(parent.writing, text, parent.display);
                output.push(engine(&b, &t));
                styles[id as usize] = Some((b, t));
            }
            2 => return output,
            code => panic!("invalid K document page {code}"),
        }
    }
}

// Beyond the shared row ID range the directory lends one handle at a
// time. K advances the child, chooses the parent and ends the walk.
pub(super) fn tree_parts(document: &Node) -> Vec<Vec<String>> {
    let (parent, text) =
        viewport().computed(Default::default(), &TextStyle::default(), Display::Block);
    let (b, t) = document.computed(parent.writing, &text, parent.display);
    let mut output = vec![engine(&b, &t)];
    let mut loans = vec![(document, b, t, [0, u64::MAX])];
    let mut state = [0; 3];
    loop {
        let published = loans.len() as u64;
        let (node, parent, text, frame) = &mut loans[state[0] as usize];
        match k::lc_observe_wide(node.children.len() as u64, published, frame, &mut state).unwrap()
        {
            0 => continue,
            1 => {
                let child = &(*node).children[state[1] as usize];
                let (b, t) = child.computed(parent.writing, text, parent.display);
                output.push(engine(&b, &t));
                loans.push((child, b, t, [0, state[2]]));
            }
            2 => return output,
            code => panic!("invalid K document loan {code}"),
        }
    }
}

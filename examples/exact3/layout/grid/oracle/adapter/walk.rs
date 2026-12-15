// K owns the cursor format and the scan checkpoint. Lend the layout tree
// only while answering the requested edge or text read.
use alloc::vec::Vec;
use exact_layout::{LayoutTree, NodeKey, TextSourceId};
use gd_native::walk::ffi as k;

pub(crate) struct Walk {
    words: Vec<u32>,
    scan: [u64; 9],
    source: Option<TextSourceId>,
}

impl Walk {
    #[cfg(test)]
    pub(crate) fn new(node: NodeKey) -> Self {
        Self::start(k::gd_child_walk(0).unwrap(), node)
    }

    pub(crate) fn start(plan: k::GdChildWalk, node: NodeKey) -> Self {
        let mut words = alloc::vec![0; 5];
        assert!(k::gd_child_begin(plan, node.index, node.generation, &mut words).unwrap());
        Self {
            words,
            scan: [0; 9],
            source: None,
        }
    }

    pub(crate) fn step(&mut self, tree: &dyn LayoutTree) -> Option<Option<NodeKey>> {
        let mut query = [0; 3];
        let op = k::la_box_children_request(&self.words, &mut query).unwrap();
        let parent = NodeKey {
            index: query[0],
            generation: query[1],
        };
        let mut scan = 0;
        let mut child = None;
        match op {
            0 => return None,
            5 => {
                let (text, version, source) = tree.text_source(parent);
                // Only equality with the held source matters. A new source
                // gets a different identity even when the bytes alias.
                let token = self.scan[1] ^ u64::from(self.source.as_ref() != Some(source));
                scan = k::la_text_scan_step(
                    &mut self.scan,
                    text.as_bytes(),
                    token,
                    parent.index,
                    parent.generation,
                    text.as_ptr().addr() as u64,
                    version.map_or(0, |v| v.0),
                    tree.text_style(parent).white_space as u32,
                    version.is_some(),
                )
                .unwrap();
                self.source = (scan == 2).then(|| source.clone());
            }
            6 => child = tree.children(parent).get(query[2] as usize).copied(),
            _ => panic!("invalid grid child request"),
        }
        let key = child.unwrap_or_default();
        let display = child.map_or(0, |n| tree.style(n).display as u32);
        let mut item = [0; 2];
        loop {
            match k::la_box_children_step(
                &mut self.words,
                scan,
                child.is_some(),
                key.index,
                key.generation,
                display,
                &mut item,
            )
            .unwrap()
            {
                1 => return Some(None),
                2 | 3 => {
                    return Some(Some(NodeKey {
                        index: item[0],
                        generation: item[1],
                    }))
                }
                4 => self.words.resize(self.words.len() + 3, 0),
                _ => panic!("invalid grid child reply"),
            }
        }
    }
}

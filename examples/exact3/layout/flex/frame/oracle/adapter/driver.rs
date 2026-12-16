fn f_run(op: u32, d: &[u32]) -> [u32; 6] {
    let mut q = [0; 6];
    flex_k::fx_f_run(op, d, &mut q).unwrap();
    q
}
fn f_key(node: NodeKey) -> u64 {
    u64::from(node.index) | (u64::from(node.generation) << 32)
}

fn f_make(
    id: u32,
    node: NodeKey,
    kind: &QuestionKind,
) -> Result<Box<dyn SolverFrame>, LayoutRefusal> {
    // Rust carries exactly one normalized question per frame, at slot zero.
    let owner = if id == 4 {
        flex_k::fx_general_flex_factory(f_key(node), f_question(kind), 0)
    } else {
        flex_k::fx_flex_factory(id, f_key(node), f_question(kind), 0)
    }
    .unwrap();
    let frame = FlexFrame {
        owner,
        state: State::Initial(kind.clone(), Default::default()),
        resume: None,
    };
    if frame.owner.frame.whole != 0 {
        Ok(Box::new(Whole(frame)))
    } else {
        Ok(Box::new(frame))
    }
}

impl FlexFrame {
    fn f_reset(&mut self, next: Option<(NodeKey, &QuestionKind)>) -> bool {
        let transfer = match next {
            None => flex_k::fx_solver_pool(&mut self.owner),
            Some((node, kind)) => {
                flex_k::fx_solver_recycle(&mut self.owner, f_key(node), f_question(kind), 0)
            }
        }
        .unwrap();
        self.resume = None;
        let scratch = match (transfer, &mut self.state) {
            (1, State::Initial(_, s) | State::Pooled(s)) => core::mem::take(s),
            (2, State::Layout(l)) => l.take_scratch(),
            (0, _) => layout::FlexScratch::default(),
            _ => unreachable!(),
        };
        self.state = match self.owner.frame.state {
            0 => State::Pooled(scratch),
            1 => State::Initial(next.unwrap().1.clone(), scratch),
            _ => unreachable!(),
        };
        true
    }
}

fn f_question(kind: &QuestionKind) -> u32 {
    match kind {
        QuestionKind::Layout(_) => 0,
        QuestionKind::Measure(_) => 1,
        QuestionKind::Intrinsic(_) => 2,
    }
}

// Keep the API's five inline words through suspension. Only a nested
// contents edge needs a larger loan. The K depth is authoritative.
fn f_children(owner: &flex_k::FxFrame, parent: NodeKey) -> Result<FrameChildren, LayoutRefusal> {
    let mut walk = [0; 5];
    if !flex_k::fx_children_open(
        owner.measured as u32,
        parent.index,
        parent.generation,
        &mut walk,
    )
    .map_err(|_| LayoutRefusal::UnsupportedSpace)?
    {
        return Err(LayoutRefusal::UnsupportedSpace);
    }
    Ok(FrameChildren::new(walk))
}

struct FrameChildren {
    inline: [u32; 5],
    more: Vec<u32>,
    scan: Option<Box<(TextSourceId, [u64; 9])>>,
}

impl FrameChildren {
    fn new(inline: [u32; 5]) -> Self {
        Self {
            inline,
            more: Vec::new(),
            scan: None,
        }
    }

    fn stack(&self) -> &[u32] {
        if self.more.is_empty() {
            &self.inline
        } else {
            &self.more
        }
    }

    fn restarted(&self, node: NodeKey) -> Self {
        let mut other = [0; 5];
        assert!(flex_k::la_box_children_restarted(
            self.stack(),
            &mut other,
            node.index,
            node.generation
        )
        .unwrap());
        Self::new(other)
    }

    fn has_raw_text(&self, tree: &dyn LayoutTree, node: NodeKey) -> bool {
        let length = match flex_k::la_box_children_scan_text(self.stack()).unwrap() {
            0 => 0,
            5 => tree.text(node).len() as u64,
            _ => unreachable!(),
        };
        flex_k::la_box_children_has_raw_text(self.stack(), length).unwrap()
    }

    // TextSourceId is opaque. While a scan is suspended retain the handle
    // and give K a different token if the tree changes the source.
    fn page(&mut self, tree: &dyn LayoutTree, node: NodeKey) -> u32 {
        let (text, version, id) = tree.text_source(node);
        let rule = if text.is_empty() {
            0
        } else {
            tree.text_style(node).white_space as u32
        };
        let mut fresh = [0; 9];
        let (token, checkpoint) = match self.scan.as_deref_mut() {
            Some((old, words)) => (words[1] ^ u64::from(&*old != id), words),
            None => (1, &mut fresh),
        };
        let size = flex_k::la_tree_scan_open(
            checkpoint,
            text.len() as u64,
            token,
            node.index,
            node.generation,
            text.as_ptr().addr() as u64,
            version.map_or(0, |v| v.0),
            rule,
            version.is_some(),
        )
        .unwrap();
        let begin = checkpoint[0] as usize;
        let end = begin + (size - 1) as usize;
        let status = flex_k::la_tree_scan_apply(checkpoint, &text.as_bytes()[begin..end]).unwrap();
        if status == 2 {
            match self.scan.as_deref_mut() {
                Some((old, _)) => *old = id.clone(),
                None => self.scan = Some(Box::new((id.clone(), fresh))),
            }
        } else {
            self.scan = None;
        }
        status
    }

    fn scan_text(&mut self, tree: &dyn LayoutTree, node: NodeKey) -> Option<bool> {
        match flex_k::la_box_children_scan_text(self.stack()).unwrap() {
            0 => Some(false),
            5 => match self.page(tree, node) {
                0 => Some(false),
                1 => Some(true),
                2 => None,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    }

    fn step(&mut self, tree: &dyn LayoutTree) -> Option<Option<NodeKey>> {
        let mut query = [0; 3];
        let request = flex_k::la_box_children_request(self.stack(), &mut query).unwrap();
        let node = NodeKey {
            index: query[0],
            generation: query[1],
        };
        let (scan, edge) = match request {
            0 => return None,
            5 => (self.page(tree, node), None),
            6 => (0, tree.children(node).get(query[2] as usize).copied()),
            _ => unreachable!(),
        };
        let child = edge.unwrap_or_default();
        let display = edge.map_or(0, |n| tree.style(n).display as u32);
        let mut item = [0; 2];
        loop {
            let walk: &mut [u32] = if self.more.is_empty() {
                &mut self.inline
            } else {
                &mut self.more
            };
            match flex_k::la_box_children_step(
                walk,
                scan,
                edge.is_some(),
                child.index,
                child.generation,
                display,
                &mut item,
            )
            .unwrap()
            {
                0 => return None,
                1 => return Some(None),
                2 | 3 => {
                    return Some(Some(NodeKey {
                        index: item[0],
                        generation: item[1],
                    }))
                }
                4 => {
                    if self.more.is_empty() {
                        self.more.extend_from_slice(&self.inline);
                    }
                    self.more.resize(self.more.len() * 2, 0);
                }
                _ => unreachable!(),
            }
        }
    }
}

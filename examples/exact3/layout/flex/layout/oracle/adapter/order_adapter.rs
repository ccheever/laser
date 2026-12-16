struct OrderedNodes(Vec<u32>);
impl Default for OrderedNodes {
    fn default() -> Self {
        Self(vec![0])
    }
}
impl OrderedNodes {
    fn len(&self) -> usize {
        self.0[0] as usize
    }
    fn priority(&self) -> u32 {
        if self.len() == 0 {
            0
        } else {
            self.0[1]
        }
    }
    fn insert(&mut self, (priority, sequence): (i32, usize), node: NodeKey) {
        let d = [
            priority as u32,
            sequence.try_into().unwrap(),
            node.index,
            node.generation,
        ];
        loop {
            match flex_k::fx_layout_order(62, &d, &mut self.0).unwrap() {
                0 => return,
                u32::MAX => panic!("invalid ordered heap"),
                n => self.0.resize(n as usize, 0),
            }
        }
    }
    fn pop_first(&mut self) -> Option<((i32, usize), NodeKey)> {
        if flex_k::fx_layout_order(63, &[0; 4], &mut self.0).unwrap() != 0 {
            return None;
        }
        let a = 1 + 4 * self.len();
        Some((
            (self.0[a] as i32, self.0[a + 1] as usize),
            NodeKey {
                index: self.0[a + 2],
                generation: self.0[a + 3],
            },
        ))
    }
}

// ABI conversion for the 17 u64 words of la_session_store_flow. An
// inactive optional payload has no meaning. Neither payload is kept here.
fn pending_words(e: OutOfFlow) -> [u64; 17] {
    use flex_k as k;
    let writing = |w: Writing| k::LaWriting {
        mode: w.mode as u32,
        direction: w.direction as u32,
    };
    let mut value = k::LaOutOfFlow {
        node: k::LaNodeKey {
            index: e.node.index,
            generation: e.node.generation,
        },
        static_position: k::LaLayoutPoint {
            x: e.static_position.x.raw(),
            y: e.static_position.y.raw(),
        },
        static_writing: writing(e.static_writing),
        has_static_rect: e.static_rect.is_some(),
        has_containing_block: e.containing_block.is_some(),
        ..Default::default()
    };
    if let Some(r) = e.static_rect {
        value.static_rect = k::LaStaticPositionRect {
            size: k::LaLayoutSize {
                width: r.size.width.raw(),
                height: r.size.height.raw(),
            },
            align: k::LaIndexPair {
                first: r.align[0] as u32,
                second: r.align[1] as u32,
            },
        };
    }
    if let Some(c) = e.containing_block {
        let b = c.padding_box;
        value.containing_block = k::LaPositioningContainer {
            padding_box: k::LaLayoutRect {
                x: b.x.raw(),
                y: b.y.raw(),
                width: b.width.raw(),
                height: b.height.raw(),
            },
            writing: writing(c.writing),
        };
    }
    let mut row = [0; 17];
    assert!(k::la_session_store_flow(&value, &mut row, 0).unwrap());
    row
}

fn pending_entry(row: &[u64; 17]) -> OutOfFlow {
    use StaticAlignment::*;
    let align = [
        Near,
        Far,
        Center,
        SafeCenterNear,
        SafeCenterFar,
        SafeFar,
        SafeNear,
        SpaceCenter,
        SpaceEnd,
        SafeSpaceCenter,
        SafeSpaceEnd,
        SafeSpaceStart,
    ];
    let value = flex_k::fx_flow_read(row).unwrap();
    let writing = |w: flex_k::LaWriting| Writing {
        mode: [
            WritingMode::HorizontalTb,
            WritingMode::VerticalRl,
            WritingMode::VerticalLr,
            WritingMode::SidewaysRl,
            WritingMode::SidewaysLr,
        ][w.mode as usize],
        direction: [Direction::Ltr, Direction::Rtl][w.direction as usize],
    };
    OutOfFlow {
        node: NodeKey {
            index: value.node.index,
            generation: value.node.generation,
        },
        static_position: LayoutPoint {
            x: U::from_raw(value.static_position.x),
            y: U::from_raw(value.static_position.y),
        },
        static_writing: writing(value.static_writing),
        static_rect: value.has_static_rect.then(|| {
            let r = value.static_rect;
            StaticPositionRect {
                size: LayoutSize {
                    width: U::from_raw(r.size.width),
                    height: U::from_raw(r.size.height),
                },
                align: [
                    align[r.align.first as usize],
                    align[r.align.second as usize],
                ],
            }
        }),
        containing_block: value.has_containing_block.then(|| {
            let c = value.containing_block;
            let b = c.padding_box;
            PositioningContainer {
                padding_box: LayoutRect {
                    x: U::from_raw(b.x),
                    y: U::from_raw(b.y),
                    width: U::from_raw(b.width),
                    height: U::from_raw(b.height),
                },
                writing: writing(c.writing),
            }
        }),
    }
}

struct PendingEntries {
    queue: flex_k::FxPending,
    slots: Vec<u64>,
}

impl Default for PendingEntries {
    fn default() -> Self {
        Self {
            queue: flex_k::fx_pending_new().unwrap(),
            slots: Vec::new(),
        }
    }
}

impl PendingEntries {
    fn len(&self) -> usize {
        self.queue.count as usize
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn push_back(&mut self, entry: OutOfFlow) {
        let row = pending_words(entry);
        loop {
            match flex_k::fx_pending_push(&mut self.queue, &mut self.slots, &row).unwrap() {
                0 => return,
                1 => panic!("pending flex entries exceed the u32 ABI"),
                words => self.slots.resize(words as usize, 0),
            }
        }
    }
    fn pop_front(&mut self) -> Option<OutOfFlow> {
        let mut row = [0; 17];
        flex_k::fx_pending_pop(&mut self.queue, &self.slots, &mut row)
            .unwrap()
            .then(|| pending_entry(&row))
    }
}

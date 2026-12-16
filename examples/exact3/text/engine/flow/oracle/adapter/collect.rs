    pub fn utf16_offset(&self, byte: usize) -> Option<usize> {
        self.collector.0.borrow_mut().offset(0, byte.try_into().ok()?).unwrap().try_into().ok()
    }

    pub fn push_text(&mut self, text: &str, source: usize, style: usize) {
        self.batch(text, source, style, false);
    }

    fn batch(&mut self, text: &str, source: usize, style: usize, controls: bool) {
        let mut owner = self.collector.0.borrow_mut();
        let first = owner.count(0).unwrap();
        let result = owner.append(0, text.as_bytes(), source as u64, style as u64,
                                  u32::MAX, controls, false).unwrap();
        assert!(result >= 0);
        drop(owner);
        self.project_items(first, None);
        if result != 0 {
            // Use the crate's actual overflow-checks setting. K has already
            // committed exactly the runs preceding the overflowing addition.
            let _ = source + text.len();
            let at = (result - 1) as usize;
            let mut owner = self.collector.0.borrow_mut();
            let first = owner.count(0).unwrap();
            assert_eq!(owner.append(0, &text.as_bytes()[at..], (source + at) as u64,
                                     style as u64, u32::MAX, controls, true).unwrap(), 0);
            drop(owner);
            self.project_items(first, None);
        }
    }

    pub fn push_bidi_edge(&mut self, mode: UnicodeBidi, direction: Direction, opening: bool,
                          source: usize, style: usize) {
        let (open, close) = crate::bidi::controls(mode, direction);
        self.batch(if opening {open} else {close}, source, style, true);
    }

    pub fn push(&mut self, kind: ItemKind, source: Range<usize>, style: usize) {
        self.store_row(kind, source, style, &[]);
    }

    fn store_row(&mut self, kind: ItemKind, source: Range<usize>, style: usize, stored: &[u8]) {
        let mut owner = self.collector.0.borrow_mut();
        let first = owner.count(0).unwrap();
        use ItemKind::*;
        let mut input = [0;12];
        let mut authored = None;
        input[0] = match kind {
            Text if !stored.is_empty() => 0,
            Text => panic!("use push_text for text"),
            InlineBoxStart {node, direction, continuation, padding_start, border_start,
                            margin_start, vertical_align, paint_only} => {
                let (tag,value,opaque) = encode_alignment(vertical_align);
                authored = opaque;
                input[2..].copy_from_slice(&[node.index,node.generation,paint_only as u32,
                    direction as u32,continuation as u32,padding_start.raw() as u32,
                    border_start.raw() as u32,margin_start.raw() as u32,tag,value]);
                1
            }
            InlineBoxEnd {node, padding_end, border_end, margin_end} => {
                input[2..4].copy_from_slice(&[node.index,node.generation]);
                input[7..10].copy_from_slice(&[padding_end.raw() as u32,border_end.raw() as u32,
                                             margin_end.raw() as u32]);
                2
            }
            EmptyInline {decorated} => { input[1] = decorated as u32; 3 }
            AtomicInline {node, width, height, baseline, out_of_flow, vertical_align} => {
                let (tag,value,opaque) = encode_alignment(vertical_align);
                authored = opaque;
                let key = owner.add_atomic(0, node.index, node.generation, width.raw(), height.raw(),
                                           baseline.raw(), tag, value, out_of_flow).unwrap();
                input[1] = u32::try_from(key).unwrap();
                4
            }
            ForcedBreak => 5,
            Tab => 6,
            SoftHyphen => 7,
            BidiControl(ch) => { input[1] = ch as u32; 8 }
        };
        assert!(owner.insert(0, &input, stored, source.start as u64, source.end as u64,
                             style as u64, u32::MAX).unwrap());
        drop(owner);
        self.project_items(first, authored);
    }

    fn project_items(&mut self, first: i64, authored: Option<AuthoredPercentage>) {
        let mut owner = self.collector.0.borrow_mut();
        let bytes = usize::try_from(owner.length(0).unwrap()).unwrap();
        let mut text = vec![0; bytes - self.text.len()];
        assert!(owner.text(0, self.text.len() as u32, &mut text).unwrap());
        self.text.push_str(core::str::from_utf8(&text).unwrap());
        self.contiguous.get_or_init(Vec::new);
        let view = self.contiguous.get_mut().unwrap();
        let mut ranges = [0; 3 * 128];
        let mut page = [0; 7 * 128];
        let count = usize::try_from(owner.count(0).unwrap()).unwrap();
        for start in (first as usize..count).step_by(128) {
            let words = &mut page[..(count-start).min(128)*7];
            assert!(owner.items(0, start as u32, words).unwrap());
            let spans = &mut ranges[..words.len()/7*3];
            assert!(owner.spans(0, start as u32, spans).unwrap());
            for (row, span) in words.chunks_exact(7).zip(spans.chunks_exact(3)) {
                let mut d = [0;10];
                use ItemKind::*;
                let kind = match row[0] {
                    0 => Text,
                    1 | 2 => {
                        assert!(owner.detail(0,row[1],&mut d).unwrap());
                        let node = NodeKey {index:d[0],generation:d[1]};
                        let [padding,border,margin] = [d[5],d[6],d[7]].map(|x| LayoutUnit::from_raw(x as i32));
                        if row[0]==1 {
                            InlineBoxStart {node,direction:[Direction::Ltr,Direction::Rtl][d[3] as usize],
                                continuation:d[4]!=0,paint_only:d[2]!=0,padding_start:padding,
                                border_start:border,margin_start:margin,vertical_align:decode_alignment(&d,authored)}
                        } else {
                            InlineBoxEnd {node,padding_end:padding,border_end:border,margin_end:margin}
                        }
                    }
                    3 => EmptyInline {decorated: row[1] != 0},
                    4 => {
                        let mut a = [0;7];
                        assert!(owner.atomic(0, row[1], &mut a).unwrap());
                        assert!(owner.detail(0,a[5],&mut d).unwrap());
                        let vertical_align = decode_alignment(&d,authored);
                        AtomicInline {node: NodeKey {index:a[0],generation:a[1]},
                            width:LayoutUnit::from_raw(a[2] as i32), height:LayoutUnit::from_raw(a[3] as i32),
                            baseline:LayoutUnit::from_raw(a[4] as i32), vertical_align, out_of_flow:a[6]!=0}
                    }
                    5 => ForcedBreak,
                    6 => Tab,
                    7 => SoftHyphen,
                    8 => BidiControl(char::from_u32(row[1]).unwrap()),
                    _ => unreachable!(),
                };
                let item = Item {kind, bytes:row[2] as usize..row[3] as usize,
                                 source:span[0] as usize..span[1] as usize, style:span[2] as usize};
                view.push(item);
            }
        }
    }
}
impl Drop for Items {
    fn drop(&mut self) {
        if let Some(arena) = &self.releases {
            let mut owner = self.collector.0.borrow_mut();
            let mut request = [0; 2];
            match owner.release(0, 0, 0, &mut request).unwrap() {
                1 => (),
                2 => {
                    drop(owner);
                    let collector = self.collector.0.clone();
                    let mut items = self.contiguous.take().unwrap_or_default().into_iter();
                    arena.retire_values(core::iter::from_fn(move || {
                        let mut owner = collector.borrow_mut();
                        let id = owner.front(0).unwrap();
                        if id == u32::MAX {
                            assert!(items.next().is_none());
                            assert!(owner.end_drain(0, &mut request).unwrap());
                            return None;
                        }
                        let count = owner.front_count(0).unwrap();
                        assert_eq!(items.by_ref().take(count as usize).count(), count as usize);
                        assert!(owner.acknowledge(0, id, count, &mut request).unwrap());
                        Some(())
                    }));
                }
                _ => panic!("refused item retirement"),
            }
        }
    }
}

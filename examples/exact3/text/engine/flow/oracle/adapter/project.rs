    // K chooses optional tables, packed cell words, shape indices and
    // payload IDs. The Rust projection retains the layout types by value.
    pub(crate) fn projected(
        owner: &mut paragraph_k::host::Session, items: &Items,
    ) -> Self {
        let n = usize::try_from(owner.count(0).unwrap()).unwrap();
        let flags = u32::try_from(owner.properties(0).unwrap()).unwrap();
        let mut text = vec![0; usize::try_from(owner.byte_count(0).unwrap()).unwrap()];
        let mut hash = [0];
        assert!(owner.publish(0, &mut text, &mut hash).unwrap());
        let mut flow = Self {
            text: exact_layout::ShapeParagraph::from(String::from_utf8(text).unwrap()),
            cells: Vec::with_capacity(n),
            ..Self::default()
        };
        assert_eq!(flow.text.hash(), hash[0]);
        if flags & 1 != 0 { flow.sources.reserve(n); }
        if flags & 2 != 0 { flow.cell_styles.reserve(n); }
        flow.has_paint_positions = flags & 4 != 0;
        flow.has_place = flags & 8 != 0;
        let mut page = [0; 7 * 128];
        for start in (0..n).step_by(128) {
            let rows = &mut page[..(n-start).min(128)*7];
            assert!(owner.project(0, start as u32, rows).unwrap());
            for r in rows.chunks_exact(7) {
                if flags & 1 != 0 { flow.sources.push((r[2], r[3])); }
                if flags & 2 != 0 { flow.cell_styles.push(r[4]); }
                if r[5] != u32::MAX {
                    let ItemKind::AtomicInline {node, width, height, baseline, vertical_align, out_of_flow}
                        = items.projected_item(r[5]).kind else { panic!("bad K atomic payload") };
                    flow.atomics.push((flow.cells.len() as u32, AtomicCell {
                        node, width, height, baseline, vertical_align, out_of_flow,
                    }));
                }
                if r[6] != u32::MAX { flow.space_or_hyphen_shapes.push(r[6]); }
                flow.cells.push(Cell {byte: r[0], ch_and_tag: r[1]});
            }
        }
        let n = usize::try_from(owner.edge_count(0).unwrap()).unwrap();
        for start in (0..n).step_by(128) {
            let rows = &mut page[..(n-start).min(128)*2];
            assert!(owner.read_edges(0, start as u32, rows).unwrap());
            for pair in rows.chunks_exact(2) {
                let mut edge = items.projected_item(pair[1]).clone();
                edge.bytes = pair[0] as usize..pair[0] as usize;
                flow.edges.push(edge);
            }
        }
        flow.finish_indices();
        assert_eq!(!flow.indices.is_empty(), flags & 16 != 0);
        flow
    }

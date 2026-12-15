"""Keep typed row codecs and reference-counted nodes in the host."""


def paged(src, stock, replace, body):
    column = src/'column.rs'
    column.write_text(column.read_text().replace('use exact_game_data::{Hasher, Writer};',
                                                 'use exact_game_data::Writer;'))
    c = (stock/'column/codec.rs').read_text()
    c = body(c, 'row_hash', '''
        crate::k::gs_row_hash(index, encoding, self.work().fault(Fault::FoldRowWords)).unwrap()''')
    c = replace(c, '                if value != 0 &&', '                side.hash.set(value);', '''
                value = crate::k::gs_column_page_hash(value, page as u32,
                    self.work().fault(Fault::HashPageNumber)).unwrap();
''')
    c = replace(c, '        if sum == 0 {', '\n    }', '''
        crate::k::gs_column_root(kind.id(), sum).unwrap()''')
    (src/'column/codec.rs').write_text(c)

    p = (stock/'paged.rs').read_text().replace('DecodeError, Hasher, Reader', 'DecodeError, Reader')
    p = replace(p, '                if indexed {', '                // SAFETY: presence names', '')
    p = replace(p, '                let mut hash = Hasher::new();', '\n            }', '''
                let hash = crate::k::gs_paged_hash(base + row as u32, w.as_bytes(), indexed).unwrap();
                work.add(Count::BytesHashed, w.as_bytes().len() as u64 + 4 * u64::from(indexed));
                sum = sum.wrapping_add(hash);''')
    p = replace(p, '        for level in (0..self.levels).rev() {', '        node\n    }', '''
        let mut path = crate::k::gs_paged_path(index, self.shift(), self.levels).unwrap();
        for _ in 0..self.levels {
            self.work.add(Count::MarkPagesProbed, 1);
            node = &node.children[(path & 31) as usize];
            path >>= 5;
        }
''')
    p = replace(p, '        for level in (0..self.levels).rev() {', '            if at == node.children.len()', '''
        let mut path = crate::k::gs_paged_path(index, shift, self.levels).unwrap();
        for level in (0..self.levels).rev() {
            let at = (path & 31) as usize;
            path >>= 5;
''')
    p = replace(p, '        let next = self\n            .len', '        let index = self.len;', '''
        let plan = crate::k::gs_paged_append(self.len, self.kind.rows as u32, self.levels).unwrap();
        let next = plan.first;
        assert_ne!(next, 0, "paged length exhausted; split the resource");
        if plan.count != self.levels {
            self.root = Rc::new(Node::branch(vec![self.root.clone()], &self.work));
            self.levels = plan.count;
        }
''')
    (src/'paged.rs').write_text(p)
    c = (stock/'paged_cursor.rs').read_text()
    c = replace(c, '        let end = self.len.min(', '        // SAFETY: every row in the span', '''
        let table = self.leaf(start).table.as_ref().unwrap();
        // SAFETY: this initialized page is retained by the immutable vector.
        let words = unsafe { Kind::mask(table.slot(0).ptr) }.each_ref().map(|word| word.get());
        let span = crate::k::gs_paged_cursor(&words[..self.kind.rows / 64], start,
                                             self.len, self.kind.rows as u32).unwrap();
        let (row, len) = (span.first as usize, span.count as usize);
        if len == 0 { return None; }
        assert!(span.count != u32::MAX, "read a dense page span; use indexed reads for sparse rows");
''')
    (src/'paged_cursor.rs').write_text(c)

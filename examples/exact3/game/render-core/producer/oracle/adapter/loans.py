"""Consume the K ranges without a vector per producer."""
def install(src):
    p=src/'renderer/sync.rs'
    s=p.read_text()
    a=s.index('        let Rows { mut by, mut placed } = rows;')
    b=s.index('        for owner in &placed',a)
    s=s[:a]+'''        let Rows { by, mut placed, spans } = rows;
'''+s[b:]
    old='for (producer, (slot, rows)) in self.slots.iter_mut().zip(&by).enumerate() {'
    assert s.count(old)==1
    p.write_text(s.replace(old,'''for (producer, slot) in self.slots.iter_mut().enumerate() {
            let range=crate::rc_native::rc_loan_group(&spans,producer.try_into().unwrap()).unwrap();
            let rows=&by[range.first as usize..][..range.count as usize];'''))
    # The world consumer retains its original sort and equality on opaque
    # Owner references during restart. It can reuse one temporary vector.
    p=src/'renderer/world.rs'
    s=p.read_text()
    begin='            for rows in &mut rows.by {'
    end='                rows.dedup_by(|a, b| a.key() == b.key());'
    assert s.count(begin)==s.count(end)==1
    s=s.replace(begin,'''            let mut temp=Vec::new();
            for span in &mut rows.spans {
                let chunk=&mut rows.by[span.first as usize..][..span.count as usize];
                temp.clear();
                temp.extend_from_slice(chunk);
                let rows=&mut temp;''')
    s=s.replace(end,end+'''
                assert!(crate::rc_native::rc_loan_shrink(span,rows.len().try_into().unwrap()).unwrap());
                chunk[..span.count as usize].copy_from_slice(rows);''')
    p.write_text(s.replace('rows.by.iter().all(Vec::is_empty)','rows.by.is_empty()'))

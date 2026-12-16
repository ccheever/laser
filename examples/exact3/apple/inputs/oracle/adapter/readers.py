"""Use the same reader projection in the mixed crate and in isolation."""
def project(s):
    def edit(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    edit('BTreeMap<u32, Document>','InputHandles<Document>')
    edit('''let previous = previous.filter(|f| f.readers.session == next.session);
            if let Some(last) = previous.filter(|_| r.header.whole == 0) {''',
        '''let action=crate::k::ai_reader_previous(previous.is_some(),
                previous.map_or(0,|f|f.readers.session),next.session,r.header.whole!=0).unwrap();
            let previous=previous.filter(|_|action!=0);
            if let Some(last)=previous.filter(|_|action==2) {''')
    edit('''removed.table == exact_scene::Table::Node as u32
                        || removed.table == exact_scene::Table::WebViewSource as u32''',
        '''crate::k::ai_reader_removed(removed.table,exact_scene::Table::Node as u32,
                        exact_scene::Table::WebViewSource as u32).unwrap()''')
    edit('''if next
                        .documents
                        .get(&node.node)
                        .is_some_and(|d| d.generation != node.generation)''',
        '''let old=next.documents.get(&node.node);
                    if crate::k::ai_reader_refresh(old.is_some(),
                        old.map_or(0,|d|d.generation),node.generation).unwrap()''')
    a=s.index('let since = previous')
    b=s.index('self.documents.insert(',a)
    return s[:a]+'''let since=previous.and_then(|frame|frame.readers.documents.get(&node))
                    .map_or(self.revision,|doc| crate::k::ai_reader_since(
                        doc.generation==target.generation,doc.number==number,
                        crate::k::ai_reader_source(doc.source.as_bytes(),source.as_bytes()).unwrap(),
                        doc.since,self.revision).unwrap());
                '''+s[b:]

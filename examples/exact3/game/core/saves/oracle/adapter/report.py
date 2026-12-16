from pathlib import Path
from routes import replace

here=Path(__file__).parent


def report(s):
    a=s.index('    fn row<const REPORT')
    b=s.index('fn prepare<const REPORT',a)
    s=s[:a]+s[a:b].replace('report: &mut LoadReport','report: &mut PackedReport')+s[b:]
    s=replace(s,'                #[cfg(all(test, debug_assertions))]\n                if self.work.scan_removed','                return Ok(());\n            }\n            let left','''
                #[cfg(all(test,debug_assertions))]
                let scan=self.work.scan_removed;
                #[cfg(not(all(test,debug_assertions)))]
                let scan=false;
                let _count=report.removed(id,&a.fields,scan);
                #[cfg(all(test,debug_assertions))]
                self.work.removed.set(self.work.removed.get()+_count);
''')
    s=s.replace('b.fields.iter().position(|n| n.tag == f.tag)', 'other(&b.fields,f.tag)')
    s=s.replace('now_fields.iter().position(|n| n.tag == f.tag)', 'other(now_fields,f.tag)')
    s=s.replace('b.fields.iter().position(|n| n.tag == f_old.tag)', 'other(&b.fields,f_old.tag)')
    s=s.replace('report.records[at].defaulted += u64::from(report.defaults(id, a, supplied, b));',
                'let found=report.added(id,&a.fields,&supplied.fields,&b.fields); report.defaulted(at,found);')
    s=s.replace('report.records[at].defaulted += u64::from(defaulted);','report.defaulted(at,defaulted);')
    s=replace(s,'    let mut defaulted = false;','    let a_rec =', '''
    let defaulted=report.added(id,old_fields,supplied_fields,now_fields);
''')
    s=s.replace('if na.id == nb.id => {','if crate::ks::gc_saves_nested(na.id,nb.id,false,&left[i],&right[j]).unwrap()==1 => {')
    s=replace(s,'                    if na.id == nb.id && !left[i].is_empty()', '                                let ns = match f_sup', '''
                    {
                        match crate::ks::gc_saves_nested(na.id,nb.id,true,&left[i],&right[j]).unwrap() {
                            1 => {
''')
    s=s.replace('(true, false) => {','2 => {').replace('(false, true) => {','3 => {').replace('(false, false) => {}','_ => {}')
    s=s.replace('    report: &mut LoadReport,\n    fault: u8,','    output: &mut LoadReport,\n    fault: u8,')
    s=s.replace('    let fault = if cfg!(debug_assertions)', '    let report=&mut PackedReport::default();\n    let fault = if cfg!(debug_assertions)')
    s=replace(s,'    let mut w = Writer::new();\n    w.raw(MAGIC);','\n}',(here/'migrated.rs').read_text())
    return s+(here/'report.rs').read_text()


def slots(s):
    s=s.replace('if p.hz != registration.hz {','if !crate::ks::gc_saves_rate(p.hz,registration.hz).unwrap() {')
    s=replace(s,'        let allocator = &mut Reader::new(p.allocator);','\n    }',(here/'restore.rs').read_text())
    s=replace(s,'        for slot in &schema.content {\n            let entry = p','                .ok_or(LoadError::UnknownResource', '''
        for (i,slot) in schema.content.iter().enumerate() {
            let index=p.content_slots.get(i).copied().unwrap_or_else(|| {
                // A segmented frame used the wide reader.
                let ids=saved_ids(p.resources.len(),p.resources.iter().map(|e|e.id));
                crate::ks::gc_saves_slot(&ids,schema.resources[*slot].id).unwrap()
            });
            let entry=p.resources.get(index as usize)
''')
    return s

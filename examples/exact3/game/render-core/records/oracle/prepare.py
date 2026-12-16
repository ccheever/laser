from pathlib import Path
here=Path(__file__).parent

def splice(s,start,end,repl):
    i=s.index(start)
    return s[:i]+repl+s[s.index(end,i):]

def counted(s):
    s=splice(s,'    if !p.layout.is_empty()', '    if selected.is_some()', '''    match k::rc_count_layout(p.layout.is_empty(),p.procedural,vertices).unwrap(){
        1=>crate::refusal::counted_layout(),
        2=>crate::refusal::counted_vertices(),
        _=>{}
    }
''')
    s=splice(s,'                let count = vertices','                if selected.is_some()', '''                let count=u32::try_from(k::rc_count_vertices(vertices,n).unwrap())
                    .unwrap_or_else(|_|crate::refusal::counted_vertices());
''')
    s=splice(s,'    #[cfg(all(test, debug_assertions))]\n    pass.store','\n}\n\nfn push(', '')
    s=s.replace('counts.index.comparisons()', 'counts.index.get().comparisons')
    return splice(s,'struct Counts {','#[cfg(all(test, debug_assertions))]\nmod tests',(here/'counts.rs').read_text())

def seams(s):
    s=splice(s,'        if draw.told_pose !=','    fn remove(&mut self, index: u32, row:', '''        let edges=k::rc_seam_edges(draw.told_pose,before.is_some_and(|r|r.told_pose),draw.count.is_some(),before.is_some_and(|r|r.record.count.is_some())).unwrap();
        if edges&1!=0 {
            changes.push((key.0,key.1.clone(),pose,PoseUse::Break,draw.told_pose));
        }
        if edges&2!=0 {member(&mut self.counted,index,draw.count.is_some())}
    }
''')
    s=s.replace('self.counted.retain(|&i| i != index);','member(&mut self.counted,index,false);')
    s=s.replace('r.scope == scope && keys.contains(&r.record.sort)','k::rc_record_in_scope(r.scope==scope,r.record.sort,keys.start,keys.end).unwrap()')
    return s+'''
use crate::rc_native as k;
fn member(values:&mut Vec<u32>,index:u32,add:bool){
    let used=values.len();
    if add {values.push(0);}
    let next=k::rc_seam_member(values,used as u32,index,add).unwrap();
    assert!(next<=values.len() as u64);
    values.truncate(next as usize);
}
'''

def records(s):
    s=s.replace('pub(crate) type Users = KeyMap<ScopeKey, u32>;', (here/'adapter/users.rs').read_text())
    s=splice(s,'            if named.get(sk).is_none()', '        }\n    }\n\n    /// Makes a key', '            named.change(sk, 0, true, names);\n')

    s=splice(s,'        let payload = self.payload.map_or', '        out\n', '''        let mut out=[0;RECORD_BYTES];
        assert!(k::rc_record_encode(self.pose,self.payload.is_some(),self.payload.map_or(0,|p|p.index),self.words[0],self.words[1],self.clip,&mut out).unwrap());
''')
    s=s.replace('(held.0 == id.generation && held.1 == id.len && held.1 != 0)','k::rc_payload_named(id.generation,id.len,held.0,held.1).unwrap()')
    s=splice(s,'        held.0 = match held.0.checked_add', '        held.1 = 0;', '''        held.0=u32::try_from(k::rc_next_generation(held.0).unwrap()).unwrap_or_else(|_|crate::refusal::payload_generations());
''')
    s=splice(s,'        let renames = was','        if let Some((_, record)) = was.filter','''        let edges=k::rc_record_set(was.is_some(),was.is_some_and(|(_,r)|(r.payload,r.poses)==(draw.payload,draw.poses)),self.seeded(RenderFault::RenameUnchanged),self.track_poses,was.map_or(0,|(_,r)|r.sort),draw.sort).unwrap();
        let renames=edges&1!=0;
''')
    s=s.replace('let placed = record.sort == draw.sort;', 'let placed=edges&2!=0;')
    s=s.replace('let before_told = was.is_some() && self.track_poses;\n        if told != before_told {','if edges&4!=0 {')
    s=s.replace('let ordered = draw.ordered_by_pose && self.has_pose_order;', '')
    s=s.replace('if ordered != was_ordered {','''let order=k::rc_record_order(draw.ordered_by_pose,self.has_pose_order,was_ordered).unwrap();
        let ordered=order&1!=0;
        if order&2!=0 {''',1)
    s=s.replace('row.scope != scope || !keys.contains(&row.record.sort)','!k::rc_record_in_scope(row.scope==scope,row.record.sort,keys.start,keys.end).unwrap()')
    return s+'\nuse crate::rc_native as k;\n'

def install(src):
    for name,adapt in [('records.rs',records),('records/seams.rs',seams),('counted.rs',counted)]:
        p=src/name
        p.write_text(adapt(p.read_text()))
    p=src/'clip.rs'
    p.write_text(splice(p.read_text().replace('        self.slot\n','        k::rc_clip_id_slot(&self.raw()).unwrap().try_into().unwrap()\n'),'struct ClipSlot {','pub(crate) type SpanList',(here/'clip.rs').read_text()))
    p.write_text(splice(p.read_text(),'fn split_spans(', 'impl crate::Records', (here/'adapter/split.rs').read_text()))
    p=src/'renderer/sync.rs'
    s=p.read_text()
    p.write_text(s[:s.index('    if linear {',s.index('pub(super) fn break_search('))]+'''    let result=crate::rc_native::rc_break_search(breaks,index,linear).unwrap();
    (result&1!=0,result>>1)
}
''')

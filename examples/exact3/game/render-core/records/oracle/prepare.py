from pathlib import Path
here=Path(__file__).parent

def splice(s,start,end,repl):
    i=s.index(start)
    return s[:i]+repl+s[s.index(end,i):]

def counted(s):
    return splice(s,'pub(crate) fn draw(', '#[cfg(all(test, debug_assertions))]\nmod tests',
                  (here/'adapter/draw.rs').read_text() + (here/'counts.rs').read_text())

def seams(s):
    s=s.replace("Key, PoseUse, Record, Row", "Key, PoseUse, Row")
    s=s.replace('use crate::poses::{Instances, Scope};', 'use crate::poses::Scope;')
    s=splice(s,'pub(crate) struct OrderHooks', 'pub(super) struct Edits', (here/'adapter/order.rs').read_text())

    s=s.replace('changes: &mut Vec<OwnerChange>', 'changes: &mut Notices')
    s=s.replace('self.observer.changed(index, before.is_none());','''if k::rc_seam_dispatch(false,self.observer.spatial().is_some(),NONE,false,false).unwrap()==8 {
            self.observer.changed(index,before.is_none());
        }''')
    s=splice(s,'        if draw.told_pose !=','    fn remove(&mut self, index: u32, row:', '''        let edges=k::rc_seam_edges(draw.told_pose,before.is_some_and(|r|r.told_pose),draw.count.is_some(),before.is_some_and(|r|r.record.count.is_some())).unwrap();
        if edges&1!=0 {
            changes.publish(Some(key.2),(key.0,key.1.clone(),pose,PoseUse::Break,draw.told_pose));
        }
        if edges&2!=0 {member(&mut self.counted,index,draw.count.is_some())}
    }
''')
    s=s.replace('r|r.told_pose','r|r.state.told!=0')
    s=splice(s,'        if let Some(s) = self.observer.spatial_mut()', '    fn moved_bound(&mut self, index: u32, pose: &Pose) {', (here/'adapter/remove.rs').read_text())
    s=s.replace('r.scope == scope && keys.contains(&r.record.sort)','k::rc_record_in_scope(r.scope==scope,r.record.sort,keys.start,keys.end).unwrap()')
    return s+(here/'adapter/notices.rs').read_text()+'''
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
    import runpy
    rows=runpy.run_path(str(here/'adapter/rows.py'))
    s=rows['chains'](s)
    s=s.replace('Edits, OwnerChange, PLAIN_ORDER','Edits, Notices, PLAIN_ORDER')
    s+='\n#[cfg(all(test, not(debug_assertions)))] use seams::OwnerChange;\n'
    s=s.replace('install_seams, OptionalRecords, OrderHooks,','install_seams, OptionalRecords, reorder, OrderHooks,')
    for method,value in [('set','draw'), ('remove','')]:
        args='key, '+('draw, ' if value else '')+'poses, to_end'
        old=f'(self.edits.{method})(self, {args})'
        assert s.count(old)==1
        s=s.replace(old, f'''match self.edits.spatial {{
            0 => self.{method}_ordered::<false>({args}),
            1 => self.{method}_ordered::<true>({args}),
            _ => unreachable!()
        }}''')
    s=s.replace('owner_changes: Vec<OwnerChange>', 'owner_changes: Notices')
    s=s.replace('owner_changes: Vec::new()', 'owner_changes: Notices::default()')
    import re
    s,n=re.subn(r'(self.owner_changes\s*)\.push\(',r'\1.publish(Some(key.2),',s)
    assert n==4,n
    s=s.replace('pub(crate) type Users = KeyMap<ScopeKey, u32>;', (here/'adapter/users.rs').read_text())
    s=splice(s,'            if named.get(sk).is_none()', '        }\n    }\n\n    /// Makes a key', '            named.change(sk, 0, true, names);\n')

    s=splice(s,'        let payload = self.payload.map_or', '        out\n', '''        let mut out=[0;RECORD_BYTES];
        assert!(k::rc_record_encode(self.pose,self.payload.is_some(),self.payload.map_or(0,|p|p.index),self.words[0],self.words[1],self.clip,&mut out).unwrap());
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
    return rows['state'](s)+'\nuse crate::rc_native as k;\n'

def install(src):
    for name,adapt in [('records.rs',records),('records/seams.rs',seams),('counted.rs',counted)]:
        p=src/name
        p.write_text(adapt(p.read_text()))
    p=src/'clip.rs'
    p.write_text(splice(p.read_text().replace('        self.slot\n','        k::rc_clip_id_slot(&self.raw()).unwrap().try_into().unwrap()\n'),'struct ClipSlot {','pub(crate) type SpanList',(here/'clip.rs').read_text()+(here/'adapter/arithmetic.rs').read_text()))
    p.write_text(splice(p.read_text(),'fn split_spans(', 'impl crate::Records', (here/'adapter/split.rs').read_text()))
    p=src/'renderer/sync.rs'
    s=p.read_text()
    old='''for slot in &mut self.slots {
            let (bytes, writes) = (slot.store.edits.reorder)(slot, scope, state, to_end);'''
    assert s.count(old)==1
    s=s.replace(old,'''for (index,slot) in self.slots.iter_mut().enumerate() {
            let (bytes, writes) = crate::records::reorder(&self.producer_of.header,index as u32,slot,scope,state,to_end);''')
    p.write_text(s[:s.index('    if linear {',s.index('pub(super) fn break_search('))]+'''    let result=crate::rc_native::rc_break_search(breaks,index,linear).unwrap();
    (result&1!=0,result>>1)
}
''')

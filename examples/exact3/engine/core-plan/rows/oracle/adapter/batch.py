"""Install the published value loans in the disposable product only."""
from pathlib import Path
import re
here=Path(__file__).parent

def apply(s,name,replace):
    if name=='rows.rs':
        s=replace(s,'    key: Value,\n    item: Value,\n    payload: Payload,','    batch: alloc::rc::Rc<Batch>,\n    payload: Payload,')
        s=replace(s,'key: self.key.clone(),','key: self.key(),')
        s=replace(s,'item: self.item.clone(),','item: self.item(),')
        s=replace(s,'key: kept.key.clone(),','key: kept.key(),')
        s=replace(s,'item: item.unwrap_or(&kept.item).clone(),','item: item.cloned().unwrap_or_else(||kept.item()),')
        s=replace(s,'&kept.item,','&kept.item(),')
        s=replace(s,'&self.kept[old_idx].item,','&self.kept[old_idx].item(),')
        s=replace(s,"fn compared<'k>(kept: &Recurring<'_>, old: &'k Kept) -> &'k Value", "fn compared(kept: &Recurring<'_>, old: &Kept) -> Value")
        s=replace(s,'    &old.item\n','    old.item()\n')
        s=replace(s,'equivalent(compared(&kept, old),','equivalent(&compared(&kept, old),')
        s=replace(s,'                    k.key,\n                    k.item,','                    k.key(),\n                    k.item(),')
        s=replace(s,'frames: Vec<Enclosing>,','head: u32,')
        s=replace(s,'frames: site.frames,','head: self.batch.enclose(site.frames),')
        s=replace(s,'    found: Vec<Nested>,','    batch: Batch,\n    found: Vec<Nested>,')
        s=replace(s,'Result<(Rendered, Vec<Nested>), Trap>', 'Result<(Rendered, Vec<Nested>, Batch), Trap>')
        s=replace(s,'Ok((r, hook.found))','Ok((r, hook.found, hook.batch))')
        s=replace(s,'let (r, nested) =','let (r, nested, batch) =')
        s+='\n'+(here/'cohort.rs').read_text()+(here/'enclosing.rs').read_text()
    if name=='install.rs':
        s=replace(s,'|k| !k.nested.is_empty()', '|k| k.batch.row()[5]!=0')
        s=replace(s,'let before = kept.nested[k].rows.bytes;',
                  'let _parent=kept.batch.pin();\n            let before = kept.nested[k].rows.bytes;')
        s=replace(s,'self.kept[i] = kept;',
                  'let _previous=self.kept[i].batch.pin();\n                    self.kept[i] = kept;')
    if name=='remade.rs':
        s=replace(s,'match exact_core_regions::template::within(&n.frames,','''let pin=kept.batch.pin();
            let frames=pin.frames(n.head);
            match exact_core_regions::template::within(&frames,''')
        s=replace(s,'let made = exact_core_regions::template::within(&n.frames,','''let pin=self.kept[self.at.indexed(id.as_str())].batch.pin();
            let frames=pin.frames(n.head);
            let made = exact_core_regions::template::within(&frames,''')
        s=replace(s,'program.window_frames(&n.frames)','program.window_frames(&frames)')
        s=replace(s,'key: kept.key.clone(),','key: kept.key(),')
        s=replace(s,'item: kept.item.clone(),','item: kept.item(),')
    if name in ('rows.rs','remade.rs'):
        s=replace(s,'.payload.key_bytes()', '.batch.row()[2] as usize')
        s=replace(s,'.payload.own()', '.batch.row()[3]!=0')
        s=replace(s,'found: Vec::new(),','batch: Batch::new(), found: Vec::new(),')
        batch='batch' if name=='rows.rs' else 'hook.batch'
        nested='nested' if name=='rows.rs' else 'hook.found'
        s,n=re.subn(r'key: keyed.key,\s*item: keyed.item,', f'batch: {batch}.publish(keyed.key,keyed.item,keyed.bytes,r.bytes,keyed.own,{nested}.len()),',s)
        assert n==(2 if name=='rows.rs' else 1)
    return s

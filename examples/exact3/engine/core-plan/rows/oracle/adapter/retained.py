from pathlib import Path
import re

def retain(s,name,replace):
    if name=='rows.rs':
        s=replace(s,'let mut dirty = BTreeSet::new();','let mut dirty=Affected(self,Default::default());')
        s=replace(s,'for &id in &dirty {','for id in dirty.keys() {')
        s=replace(s,'dirty.iter().chain(inner.keys())','dirty.keys().iter().chain(inner.keys())')
        s=replace(s,'let mut ids: BTreeSet<&str> = dirty.keys().iter().chain(inner.keys()).copied().collect();','let mut ids=Affected(self,dirty.1.clone()); ids.extend(inner.keys().copied());')
        s=replace(s,'for id in ids {','for id in ids.keys() {')
        s=replace(s,'render.sort_unstable_by_key(|&(_, idx)| idx);','let ordered_render=visit_order(render,|t|t.1); render=ordered_render;')
        s=replace(s,'ordered.sort_unstable_by_key(|(_, index, _)| *index);','let ordered=visit_order(ordered,|t|t.1);')
        s=replace(s,'let mut ordered: Vec<_> = render','let ordered: Vec<_> = render')
        lo=s.index('    reads: BTreeSet<usize>,',s.index('pub(crate) struct Kept {'))
        s=s[:lo]+'    payload: Payload,\n'+s[s.index('    nested: Vec<Nested>,',lo):]
        s=replace(s,'kept.slots = slots.by_ref().take(width).collect();','kept.payload.attach(slots.by_ref().take(width));')
        s=replace(s,'kept.slots = old.slots.clone();','kept.payload.attach(old.payload.slots());')
        s=replace(s,'kept.slots = vec![id];','kept.payload.attach([id]);')
        s=replace(s,'for &id in old.into_iter().flat_map(|k| &k.slots)','for id in old.into_iter().flat_map(|k| k.payload.slots())')
        s=replace(s,'k.slots.first().copied()','(k.payload.len()!=0).then(||k.payload.slot(0))')
        s=replace(s,'k.reads,','k.payload.cells().into_iter().collect::<BTreeSet<_>>(),')
        s=replace(s,'self.key_bytes,','self.payload.key_bytes(),')
        s=replace(s,'self.own,','self.payload.own(),')
    if name in ('rows.rs','remade.rs'):
        s,n=re.subn(r'reads: r\.reads,\s*key_bytes: keyed\.bytes,\s*own: keyed\.own,\s*bytes: r\.bytes,\s*slots(?:: Vec::(?:new\(\)|with_capacity\(width\)))?,',
                    'payload: Payload::new(&r.reads, keyed.bytes, keyed.own, r.bytes),',s)
        assert n==(2 if name=='rows.rs' else 1),n
        if name=='remade.rs':
            s=replace(s,'let made = Kept {','let mut made = Kept {')
            s=replace(s,'done.push((made, at_patch));','made.payload.attach(slots);\n            done.push((made, at_patch));')
        s=re.sub(r'\b(k|kept)\.(key_bytes|own|bytes)\b',r'\1.payload.\2()',s)
        s=s.replace('.slots[0]','.payload.slot(0)').replace('.slots.len()','.payload.len()')
        s=re.sub(r'\b(kept|made|old)\.slots\b',r'\1.payload.slots()',s)
    if name=='rows.rs':
        s+='\n#[allow(unused_imports, dead_code)]\nmod payload_ffi {include!(concat!(env!("OUT_DIR"),"/payload.rs"));}\n'
        s+=Path(__file__).with_name('retained.rs').read_text()
    if name=='install.rs':
        s=replace(s,'kept.bytes = kept.bytes - before + kept.nested[k].rows.bytes;',
                  'kept.payload.reprice(before, kept.nested[k].rows.bytes);')
        s=replace(s,'before: &BTreeSet<usize>,','before: &[usize],')
        s=replace(s,'after: &BTreeSet<usize>|','after: &[usize]|')
        s=replace(s,'let empty = BTreeSet::new();','')
        s=replace(s,'let (before, after) = (old.map_or(&empty, |k| &k.reads), new.as_ref());',
                  'let before = old.map(|k| k.payload.cells()).unwrap_or_default();\n            let after = new.as_ref();')
        s=replace(s,'                before,\n                after.map_or(&empty, |k| &k.reads),',
                  '                &before,\n                &after.map(|k| k.payload.cells()).unwrap_or_default(),')
        for side in ['old','after']:
            s=replace(s,f'&nested_cells({side}),',f'&nested_cells({side}).into_iter().collect::<Vec<_>>(),')
        s=replace(s,'id, &before, &after);','id, &before.into_iter().collect::<Vec<_>>(), &after.into_iter().collect::<Vec<_>>());')
    return s

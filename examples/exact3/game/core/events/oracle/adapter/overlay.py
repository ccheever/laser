"""Build out of tree. Keep every test byte identical."""
import os
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
reference = Path(os.environ["RUST_TREE"])
root = Path(sys.argv[1])
shutil.copytree(reference, root, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
src = root / 'game/core/src'
with (src/'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod events {
    #[link(name="events",kind="static")]
    extern "C" {}
    include!(env!("EVENTS_ABI"));
}
''')
shutil.copyfile(here/'development.rs',src/'development.rs')
contacts = src/'input/contacts.rs'
contacts.write_text(contacts.read_text().split('#[cfg(exact_game_two_contacts)]\nimpl HeldContact')[0]
                    + (here/'contacts.rs').read_text())
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(root)).read_bytes()
p = src/'input.rs'
s = p.read_text()
s = s[:s.index('    /// Admits due')] + s[s.index('    /// Commits buffered'):]
p.write_text(s+(here/'frame.rs').read_text()+(here/'admit.rs').read_text())
s=p.read_text()
def replace(start, end, new):
    global s
    a=s.index(start)
    b=s.index(end,a+len(start))
    s=s[:a]+new+s[b:]

replace('    /// Queues an event behind', '    /// Forgets the queued', '')
replace('    fn held(&mut self, player:', '    /// Messages sent into', '')
replace('    /// The largest window', "    /// The player's pointer", '')
replace('    pub fn cancelled_pointer(', '    /// The sample', '''    pub fn cancelled_pointer(&self) -> Option<Self> {
        let bytes=encode(self);
        let mut dst=vec![0;bytes.len()];
        let n=k::gc_input_kind_cancelled_pointer(&bytes,cfg!(exact_game_two_contacts),&mut dst).unwrap();
        (n!=0).then(||crate::data::decode(&dst[..n as usize]).unwrap())
    }
''')
s=s.replace('match self {\n            Self::Pointer(sample)', '''if k::gc_input_kind_pointer_sample(&encode(self),cfg!(exact_game_two_contacts)).unwrap()==u32::MAX {return None;}
        match self {
            Self::Pointer(sample)''')
s=s.replace('!self.input.pending.queue.is_empty() || !self.input.moves.is_empty()',
            'k::gc_sim_input_waits(self.input.pending.queue.len() as u32,self.input.moves.len() as u32).unwrap()')
s=s.replace('self.queue.iter().any(crate::development::reserved)',
            'k::gc_events_pending_reserved(&encode(&self.queue)).unwrap()==1')
s=s.replace('.filter(move |c| c.player == player)', '.filter(move |c| k::gc_player_input_pointers(player.0,c.player.0).unwrap())')
s=s.replace('.filter(move |c| c.0 == player)', '.filter(move |c| k::gc_player_input_contacts(player.0,c.0.0,true).unwrap())')
replace('        let now = self.tick();\n        for event in &self.input.pending.queue', '\n    }', '''        let bytes=anchor.map(|a|encode(&a)).unwrap_or_default();
        let q=encode(&self.input.pending.queue);
        let mut dst=[0;8];
        let n=match slot{
            None=>k::gc_sim_contact_anchor(&q,&bytes,self.tick().0,player.0,view,&mut dst),
            Some(s)=>k::gc_sim_slot_anchor(&q,&bytes,self.tick().0,player.0,view,s as u32,&mut dst),
        }.unwrap();
        (n!=0).then(||crate::data::decode(&dst[..n as usize]).unwrap())''')
s=s.replace('crate::data::decode(&self.payload)', '''let mut dst=vec![0;self.payload.len()];
        let n=k::gc_inbound_value(&encode(self),&mut dst).unwrap();
        crate::data::decode(&dst[..n as usize])''')
p.write_text(s+(here/'player.rs').read_text())
s=p.read_text()
replace('    /// The pending input a save holds','    pub(crate) fn content(', '')
replace('    /// Logical contacts still down','\n}\n\n/// Input as a tick', '')
replace('    pub(crate) fn hash_moves(', '    /// Forgets the queued', '')
replace('macro_rules! visits', 'type Edge', '')
replace('    /// Reused by event ordering', '    #[cfg(debug_assertions)]', '')
s=s.replace('use exact_game_data::OrderedMap;', '').replace('let mut anchor = match','let anchor = match')
p.write_text(s+(here/'pending.rs').read_text())
s=p.read_text()
replace('        self.queue.retain_mut(|event|', '\n    }', '''        let steps:Vec<u64>=steps.iter().flat_map(|s|[s.source(),s.destination().unwrap_or(0),
            if s.is_typed(){2}else{u64::from(s.destination().is_some())}]).collect();
        self.queue.retain_mut(|e| {
            let InputKind::Content{resource,..}=&mut e.kind else{return true};
            let v=k::gc_events_migrate_content(*resource,&steps).unwrap();
            *resource=v.resource;
            v.keep==1
        });''')
s=s.replace('crate::development::DELIVERY && self.development_pending()',
            'crate::development::DELIVERY && k::gc_events_delivery_check(self.development_pending(),true).unwrap()!=0')
s=s.replace('let n=k::gc_inbound_value(&encode(self),&mut dst).unwrap();', '''let n=k::gc_inbound_value(&encode(self),&mut dst).unwrap();
        let mut shape=Writer::new();
        T::shape().encode(&mut shape);
        let mut nodes=vec![0;shape.as_bytes().len()*8+8];
        let verdict=k::gc_events_value(shape.as_bytes(),&dst[..n as usize],&mut nodes).unwrap();
        if verdict.code!=0{
            // The public Rust type supplies its own diagnostic names.
            return Err(crate::data::decode::<T>(&dst[..n as usize]).err()
                .unwrap_or(DecodeError::Invalid{at:verdict.at as usize,what:"a typed payload"}));
        }''')
replace('        let edge = |edges: &[Edge]|', '            let action = action.to_owned();', '''        let down=k::gc_player_input_pressed(&edges(&self.pressed),player.0,action.as_bytes()).unwrap();
        let up=k::gc_player_input_released(&edges(&self.released),player.0,action.as_bytes()).unwrap();
        let held=k::gc_player_input_held(&encode(&self.pending.held),player.0,action.as_bytes()).unwrap();
        if k::gc_events_tapped(down,up,held).unwrap(){
''')
replace('        let same = |a: &Edge', '\n    }', '''        let mut w=Writer::new();
        let mut sites=Vec::<At>::new();
        w.len(taps.len());
        for ((player,name),loc) in &taps {
            player.encode(&mut w);
            let mut ordinal=0;
            if let Some(site)=loc {
                ordinal=1+sites.iter().position(|old|k::gc_events_tap_site(
                    old.file().as_bytes(),site.file().as_bytes(),old.line(),site.line(),old.column(),site.column()
                ).unwrap()).unwrap_or_else(||{sites.push(*site);sites.len()-1});
            }
            w.u64(ordinal as u64);
            name.encode(&mut w);
        }
        let mut indices=vec![0;taps.len()];
        let n=k::gc_events_held_only(w.as_bytes(),&mut indices).unwrap();
        indices[..n as usize].iter().map(|&i|{
            let ((pl,name),site)=&taps[i as usize];
            (*pl,name.clone(),site.unwrap())
        }).collect()''')
p.write_text(s)

# The tag test calls derived Data directly. Replace only InputKind's
# runtime tag operations in the scratch expansion. Retain the application's
# field codecs and static metadata, including the saved variant ids.
derive = root/'game/derive/src/data.rs'
tokens = derive.read_text()
assert tokens.count('w.u32(#tag);') == 1
start = tokens.index('        encodes.push(quote! {', tokens.index('fn choice('))
end = tokens.index('        alts.push(quote! {', start)
arms = tokens[start:end].replace('w.u32(#tag);', 'w.u32(#write_tag);').replace('#tag =>', '#read_tag =>')
assert arms.count('#read_tag =>') == 2
derive.write_text(tokens[:start] + '''
        let (write_tag, read_tag) = if ty == "InputKind" {
            (quote!(crate::events::gc_events_kind_write(
                #name.as_bytes(), cfg!(exact_game_two_contacts)).unwrap()),
             quote!(wire if crate::events::gc_events_kind_is(
                wire, #name.as_bytes(), cfg!(exact_game_two_contacts)).unwrap()))
        } else {
            (quote!(#tag), quote!(#tag))
        };
''' + arms + tokens[end:])

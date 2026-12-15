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

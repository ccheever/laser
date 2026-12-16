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
# Keep the Anchors struct; its rows and every operation on them are K's.
contacts = src/'input/contacts.rs'
held = '#[cfg(exact_game_two_contacts)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]\npub(crate) struct HeldContact'
assert contacts.read_text().count(held) == 1
prefix = contacts.read_text().split(held)[0]
assert prefix.count('#[derive(Clone, Debug, Default, PartialEq)]\npub(crate) struct Anchors {') == 1
# K writes the Debug text of the struct and its rows (adapter/contacts.rs).
contacts.write_text(prefix.replace('#[derive(Clone, Debug, Default, PartialEq)]\npub(crate) struct Anchors {', '#[derive(Clone, Default, PartialEq)]\npub(crate) struct Anchors {') + (here/'contacts.rs').read_text())
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(root)).read_bytes()
p = src/'input.rs'
s = p.read_text()
anchor = '#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]\npub(crate) struct ContactAnchor(Player, u32, [i32; 2]);\n'
assert s.count(anchor) == 1
s = s.replace(anchor, (here/'anchor.rs').read_text())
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
            'k::gc_sim_input_waits(self.input.pending.queue.len().try_into().unwrap(),self.input.moves.len().try_into().unwrap()).unwrap()')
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

# The generic Rust Data trait visits fields through its concrete Writer.
# Only the command adapter selects a K field sink. Other writers and the
# unmodified oracle use the original encoding. No callback enters K.
codec = root/'game/data/src/codec.rs'
writer = codec.read_text()
prefix, body = writer.split('pub struct Writer {', 1)
writer = prefix + '''pub struct Writer {
    event_sink: Option<fn(u32, u64, &mut [u8]) -> usize>,''' + body
writer = writer.replace('impl Writer {', '''impl Writer {
    pub fn event_fields(sink: fn(u32, u64, &mut [u8]) -> usize) -> Self {
        Self { event_sink: Some(sink), bytes: Vec::new() }
    }
    fn event_word(&mut self, kind: u32, bits: u64) -> bool {
        let Some(sink) = self.event_sink else { return false };
        let mut dst = [0; 8];
        let n = sink(kind, bits, &mut dst);
        self.bytes.extend_from_slice(&dst[..n]);
        true
    }
''', 1)
writer = writer.replace('self.bytes.extend_from_slice(&v.to_le_bytes());', '''
            let kind = match stringify!($name) {
                "u8"=>1, "u16"=>2, "u32"=>3, "u64"=>4,
                "i8"=>5, "i16"=>6, "i32"=>7, "i64"=>8, _=>unreachable!(),
            };
            if !self.event_word(kind, v as u64) {
                self.bytes.extend_from_slice(&v.to_le_bytes());
            }''', 1)
for ty, kind, value in [('bool',0,'v'), ('f32',9,'v.to_bits()'), ('f64',10,'v.to_bits()')]:
    signature = f'pub fn {ty}(&mut self, v: {ty}) {{'
    assert writer.count(signature) == 1
    writer = writer.replace(signature, signature + f'\n        if self.event_word({kind}, {value} as u64) {{ return }}')
writer = writer.replace('self.bytes[at..at + 4].copy_from_slice(&len.to_le_bytes());', '''
        if let Some(sink) = self.event_sink {
            assert_eq!(sink(3, len as u64, &mut self.bytes[at..at+4]), 4);
        } else {
            self.bytes[at..at + 4].copy_from_slice(&len.to_le_bytes());
        }''', 1)
codec.write_text(writer)

# Keep the Rust type and its borrows. Let K choose the projections.
s=p.read_text()
replace('            None => self\n                .input\n                .anchors', '\n        };', '''            None => self.input.anchors.primary_anchor(player, view),''')
s=s.replace('        &self.messages\n', '''        let span=k::gc_events_messages(self.messages.len().try_into().unwrap()).unwrap();
        &self.messages[span.first as usize..][..span.count as usize]
''')
s=s.replace('            input: self,\n            player,', '''            input: self,
            player: Player(k::gc_events_player_index(player.0,self.tick.0).unwrap()),''')
replace('        self.queue.iter().filter_map(|e| match e.kind {','\n    }', '''        self.queue.iter().enumerate().filter_map(|(i,e)| {
            if !e.kind.projects(i,6) {return None}
            let InputKind::Content{resource,digest}=e.kind else{unreachable!()};
            Some((e.at,resource,digest))
        })''')
replace('        self.queue\n            .iter()\n            .filter(|e| matches!(e.kind, InputKind::Arguments', '\n    }', '''        self.queue.iter().enumerate().filter_map(|(i,e)| e.kind.projects(i,4).then_some(e.at))''')
replace('        self.queue\n            .iter_mut()\n            .filter_map(|event|', '\n    }', '''        self.queue.iter_mut().enumerate().filter_map(|(i,e)| {
            if !e.kind.projects(i,4) {return None}
            let InputKind::Arguments(bytes)=&mut e.kind else{unreachable!()};
            Some(bytes)
        })''')
replace('        f.debug_struct("Input")', '\n    }', '''        let mut fields=[0;8];
        let n=k::gc_events_debug(&mut fields).unwrap();
        let mut debug=f.debug_struct("Input");
        for field in &fields[..n as usize] {
            match field {
                0=>debug.field("held",&self.pending.held),
                1=>debug.field("tick",&self.tick),
                2=>debug.field("buffered",&self.pending.presses),
                3=>debug.field("consumed",&self.consumed.borrow()),
                4=>debug.field("messages",&self.messages),
                5=>debug.field("pressed",&self.pressed),
                6=>debug.field("released",&self.released),
                7=>debug.field("pointers",&self.pointers),
                _=>unreachable!(),
            };
        }
        debug.finish()''')
p.write_text(s)

# A checkpoint transfers Pending by ownership. Empty scratch containers
# use Rust's default representation. K initializes the live tick state.
replace('        Input {\n            pending,', '\n    }', '''        let state=k::gc_events_resume().unwrap();
        Input {
            pending,
            tick: Tick(state.tick),
            #[cfg(debug_assertions)]
            fold_visits: state.visits.try_into().unwrap(),
            ..Input::default()
        }''')
replace('        if let Some(v) = &mut self.volatile {', '\n    }', '''        if k::gc_events_press_index(self.volatile.is_some()).unwrap()==1 {
            return self.volatile.as_mut().unwrap();
        }
        &mut self.pending.presses''')
s=s.replace('let buffered = self.volatile.as_ref().unwrap_or(buffered);',
            '''let buffered = if k::gc_events_press_index(self.volatile.is_some()).unwrap()==1 {
            self.volatile.as_ref().unwrap()
        } else { buffered };''')
s=s.replace('        self.pending.queue.clear();', '''        let q=&mut self.pending.queue;
        let span=k::gc_events_pending_rows(q.len().try_into().unwrap(),true).unwrap();
        q.truncate(span.count as usize);''')
s=s.replace('        self.queue.iter()\n    }', '''        let span=k::gc_events_pending_rows(self.queue.len().try_into().unwrap(),false).unwrap();
        self.queue[span.first as usize..][..span.count as usize].iter()
    }''')
assert s.count('k::gc_events_pending_rows(')==2
assert s.count('k::gc_events_press_index(')==3
p.write_text(s)

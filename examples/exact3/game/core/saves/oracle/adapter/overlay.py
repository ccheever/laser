from pathlib import Path
import os
import shutil
import sys
from plan import admission, plan, evolution
from report import report, slots
from routes import adopt, replace, routes


def install(path, body):
    if path.read_text()!=body:
        path.write_text(body)


here = Path(__file__).parent
root = Path(sys.argv[1]) / 'integrated'
reference = Path(os.environ['RUST_TREE'])
if not root.exists():
    shutil.copytree(reference, root, symlinks=True)
src = root / 'game/core/src'
stock = reference / 'game/core/src'
lib = (stock/'lib.rs').read_text() + '''
#[allow(unsafe_code, unused_imports, dead_code)]
mod ks {
    #[link(name = "saves", kind = "static")]
    extern "C" {}
    include!(env!("SAVES_ABI"));
}
'''
install(src/'lib.rs',lib)
s = (stock/'save.rs').read_text()
s=replace(s,'impl fmt::Display for LoadError','impl std::error::Error for LoadError',(here/'display.rs').read_text()+'''
impl fmt::Display for LoadError {
    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {
        match self {
            Self::Content(e)=>crate::content::display(e,f),
            Self::Registration(e)=>e.fmt(f),
            Self::Decode(e)=>match save_message(self) {
                Some(text)=>f.write_str(&text), None=>e.fmt(f)
            },
            _=>f.write_str(&save_message(self).unwrap())
        }
    }
}
''')
a = s.index('    #[inline(never)]\n    fn read_entries_counted')
b = s.index('    #[inline(never)]\n    pub fn read(', a)
c = s.index('    fn read_counted', b)
d = s.index('\n}', c)
# Individual wire lengths are u32, but the complete save can exceed
# the single-slice ABI. Preserve the stock segmented reader only for
# such loans, with the same K header and the stock pending validation.
prefix = s.index('    /// What every save begins with',a)
wide = s[a:prefix]+s[c:d].replace('fn read_counted','fn read_wide')
wide=wide.replace("r.bytes()?", "section_loan(r)?")
wide=wide.replace("let name = r.str()?;", """let at=r.position();
            let name=std::str::from_utf8(section_loan(r)?)
                .map_err(|_|DecodeError::Invalid{at,what:"UTF-8"})?;""")
gate = s[s.index('        let (pending, moves, anchors) = Pending::read',s.index('    fn inspect_input(')):]
gate = gate[:gate.index('        Ok(SaveHeader {')]
body = (here/'parse.rs').read_text()
wide=wide.replace('            version: saved,',"""
            catalog:crate::ks::GcSavesParsed{logic:identity.logic,content:identity.content,..Default::default()},
            content_slots:Scratch::new(0), directory:Scratch::new(0),
            version: saved,""")
registered=s[b:c].replace('Self::read_counted::<false>(bytes, &mut || {})',
    'Self::read_sections_k::<false>(bytes,&mut ||{},None,None)').replace(
    'Self::read_counted::<','Self::read_sections_k::<').replace(
    '(bytes, &mut count)','(bytes,&mut count,None,Some(_schema))').replace(
    'Self::read(bytes)','Self::read_sections_k::<false>(bytes,&mut ||{},None,Some(_schema))')
s=s[:a]+registered+body+wide+s[d:]
s=s.replace("pub(crate) struct Parsed<'a> {","""pub(crate) struct Parsed<'a> {
    catalog:crate::ks::GcSavesParsed,
    directory:Scratch<crate::ks::GcParsedEntry,32>,
    content_slots:Scratch<u32,16>,""")
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(root)).read_bytes()
s=replace(s,'fn digest(scratch:', 'fn settle_queued(', '')
s=replace(s,'    fn digest(&self,','    /// A digest of what determines', (here/'write.rs').read_text())
a=s.index('        self.whole();',s.index('pub(crate) fn save_retained'))
b=s.index('\n    }',a)
s=s[:a]+(here/'retained.rs').read_text()+s[b:]
s=admission(s)
s=replace(s,'        if let Some(hook) = &schema.registration.load_hook {','    }\n    #[allow(clippy::too_many_arguments)]\n    fn load_ready', '''
        migration::migrated_load(bytes,calls,schema,fault,hier,source,None)
''')
s=replace(s,'        let p = Parsed::read(bytes)?;\n        let (pending, moves, anchors) = Pending::read','        Ok(SaveHeader {','''
        let p=Parsed::read_sections_k::<false>(bytes,&mut ||{},Some(capsule),None)?;
''')
s=s.replace('    fn inspect_input(bytes: &[u8], capsule: bool) -> Result<SaveHeader, LoadError> {', """
    fn inspect_input(bytes: &[u8], capsule: bool) -> Result<SaveHeader, LoadError> {
        Self::inspect_origin(bytes,capsule).map(|(h,_)|h)
    }
    fn inspect_origin(bytes:&[u8],capsule:bool)->Result<(SaveHeader,crate::ks::GcSavesParsed),LoadError> {""")
s=s.replace('        Ok(SaveHeader {','        Ok((SaveHeader {')
s=replace(s,'        })\n    }\n\n    /// The pending input','    /// The pending input',"""
        },p.catalog))
    }

""")
s=replace(s,'        pending.delivery_checked()?;','        let resources = match schema.registration.content_ops','''
        input_gate(p.input,p.tick,p.version,false)?;
''')
s=replace(s,'        p.args_shape.evolved(&(calls.args_shape)()', '        #[cfg(debug_assertions)]', '''
        let shape=active_shape(calls,&schema);
        saved_wire(&p.args_shape,&shape,0,&mut wire)?;
        let mut words=[0;16];
        let (current,setup)=saved_words(&shape,p.args,p.content_args,&mut words);
        let args=(calls.args)(current,&wire)?;
        let content_args=(calls.args)(setup,&wire)?;
''')
s=replace(s,'        for queued in pending.arguments() {','        sim.input.pending = pending;', '''
        sim.queued=saved_queue(&sim,calls,&shape,&wire,&mut pending,p.tick,keep,&argument_rows(p.input,p.version))?;
''')
s=s.replace('Calls::of::<G>()','saved_calls::<G>()').replace('.check_layouts((calls.args_shape)())','.check_layouts(active_shape(calls,&schema))')
s=s.replace('        sim.rebuild();','        rebuild_saved(&mut sim.world)?;')
s=replace(s,'        let (mut pending, moves, anchors) = Pending::read(p.input, p.version)?;', '        input_gate(p.input,p.tick,p.version,false)?;', '''
        let mut batch=Scratch::<u8,256>::new(p.input.len());
        let mut candidate=Scratch::<u8,256>::new(p.input.len());
        let n=crate::ks::gc_saves_events(p.input,p.version,cfg!(exact_game_two_contacts),false,&mut batch,&mut candidate).unwrap();
        if n==u32::MAX {
            // Recover the original typed diagnostic on a malformed batch.
            Pending::read(p.input,p.version)?;
            return Err(DecodeError::Invalid{at:0,what:"a pending event directory"}.into())
        }
        let (mut pending,moves,anchors)=Pending::read(&candidate[..n as usize],p.version)?;
''')
s=s.replace('sim.world.boundary();','saved_boundary(&mut sim.world);')
s=s.replace('        let world = Self::load_world(&slots,&p,',"""
        let prepared=prepare_content(&p,&schema,&pending,source);
        let world = Self::load_world(&slots,&p,""")
s=s.replace('            let content = schema.registration.content_ops();',"""
            let saved=prepared.as_ref().filter(|x|x.id==entry.id).map_or(saved,|x|x.digest);
            let content = schema.registration.content_ops();""")
s=s.replace('let current = (content.digest)(&sim.world.resources, *slot);',
            'let current=resolved_digest(&schema,*slot,source,saved,(content.digest)(&sim.world.resources,*slot));')
s+=(here/'stream.rs').read_text()+(here/'registered.rs').read_text()+(here/'shared.rs').read_text()+(here/'staging.rs').read_text()+(here/'providers.rs').read_text()
install(src/'save.rs',slots(s+(here/'input.rs').read_text()).replace('// WIDE_INPUT_VALIDATION',gate))
migration=report(plan(routes((stock/'save/migration.rs').read_text())))
# Only the destination uses the current registration. The source remains
# the saved shape, followed by the declared steps in their original order.
migration=migration.replace('Calls::of::<G>()','saved_calls::<G>()')
migration=migration.replace('.check_layouts((calls.args_shape)())','.check_layouts(active_shape(calls,&schema))')
migration=migration.replace('args.finish::<REPORT>((calls.args_shape)())','args.finish::<REPORT>(active_shape(calls,schema))')
assert '(calls.args_shape)()' not in migration
migration=migration.replace('.map(|r| (r.shape)())','.map(|r|registered_target(r))')
migration=replace(migration,'    let mut argument = |bytes:', '        let (mut r, mut w) = (Reader::new(bytes), Writer::new());', (here/'prepare.rs').read_text())
install(src/'save/migration.rs',evolution(migration))
install(src/'save/adopt.rs',adopt((stock/'save/adopt.rs').read_text()))

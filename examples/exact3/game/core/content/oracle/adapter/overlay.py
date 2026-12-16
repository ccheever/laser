"""Create a detached Cargo workspace. Only replace production bodies in scope."""
from pathlib import Path
import os, shutil, tempfile
group=Path(os.environ['GROUP'])
reference=Path(os.environ['RUST_TREE'])
root=Path.cwd()/'integrated'
if not root.exists():
    shutil.copytree(reference,root,symlinks=True)
# Regenerate from stock even on a retry. Only publish files whose bytes
# changed, so the Cargo preparatory build can reuse unchanged artifacts.
stage=tempfile.TemporaryDirectory(dir=Path.cwd())
src=Path(stage.name)/'src'
shutil.copytree(reference/"game/core/src", src)
here=group/'oracle/adapter'
for file in ['pack.rs','command_value.rs']:
    shutil.copyfile(here/file,src/'authoring'/file)
with (src/'lib.rs').open('a') as f:
    f.write("""
#[allow(unsafe_code, unused_imports, dead_code)]
mod content_k {
    #[cfg(not(target_arch="wasm32"))]
    #[link(name = "content",kind="static")]
    extern "C" {}
    include!(env!("CONTENT_ABI"));
}
""")
def replace(file,start,end,body):
    p=src/file
    s=p.read_text()
    i=s.index(start)
    j=s.index(end,i+len(start))
    p.write_text(s[:i]+body+s[j:])

# Reuse History's unchanged checkpoint adapter in the detached workspace.
# The sim module imports its locals into checkpoints.rs via use super::*.
apply=(group.parent/'history/oracle/adapter/apply.rs').read_text()
replace('checkpoints.rs','    fn apply(&mut self, state: &State, pages: bool)',
        '    #[cfg(debug_assertions)]\n    pub(crate) fn order_copy',apply)
with (src/'checkpoints.rs').open('a') as f:
    f.write('\nuse crate::content_k as k;\n')
replace('authoring.rs','        /// The numeric leaf' ,'        /// Lists a game','')
replace('content.rs','    let mut h = Hasher::new();','\n}', '    crate::content_k::gc_content_hash(bytes).unwrap()')
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(reference/file.relative_to(root)).read_bytes()
shutil.copyfile(here/'look_read.rs',src/'look_read.rs')
replace('look_rows.rs','/// Typed values','/// An opaque host',(here/'rows.rs').read_text())
replace('look_rows.rs','impl LookPart {','#[cfg(all(test, debug_assertions))]',(here/'part.rs').read_text())
replace('look_rows.rs','        if let Some(previous)','        self.0.push','')
replace('look_rows.rs','        if let Some(error) = readers.1.take()', '        Ok(readers)',"""
        let ids=readers.0.iter().map(|r|r.0).collect::<Vec<_>>();
        let duplicate=k::gc_content_readers(&ids).unwrap();
        if duplicate!=0 {
            return Err(no::look_type(readers.0[(duplicate>>32) as usize].2, readers.0[duplicate as u32 as usize].2));
        }
""")

def sub(file,a,b,expected=1):
    p=src/file
    s=p.read_text()
    assert s.count(a)==expected, a
    p.write_text(s.replace(a,b))

sub('look_rows.rs','use crate::present::scopes as no;', (here/'look_error.rs').read_text())
sub('look_rows.rs',", Option<Fragment>);",");")
sub('look_rows.rs','#[derive(Clone, Data)]\nstruct ', 'struct ',2)
sub('look_rows.rs','struct Part {',"""#[cfg(not(all(test,debug_assertions)))]
type Part = Transport;
#[cfg(all(test,debug_assertions))]
struct Part {""")
sub('look_rows.rs','struct LookBytes {','#[cfg(all(test,debug_assertions))]\nstruct LookBytes {')
sub('look_rows.rs','    #[data(owned)]\n','',3)
sub('look_rows.rs','self, fnv1a, refusal::Fragment','self, refusal::Fragment')
sub('look_rows.rs','mod tests {','mod tests {\n    use crate::data::fnv1a;')
sub('look_rows.rs','let id = fnv1a(T::NAME.as_bytes());','let id = k::gd_fnv1a(T::NAME.as_bytes()).unwrap();')
replace('content.rs','macro_rules! refusals {','pub(crate) fn raise(',(here/'refusals.rs').read_text())
replace('content.rs','refusals! {\n    insertion(resource: &\'static str) = "E0498":','pub(crate) fn display(', '')
replace('content.rs','fn content_limit() -> Fragment {','\n}', """
fn content_limit() -> Fragment {
    let what = "at most 256 MiB of distinct active and pending content bytes; split content or reduce pending edits";
    fragment(121, "E0121", 0, what, 0, 0)""")
# Hand the sealed four-byte field to the game decoder before the
# registered maker can observe it. Other layouts keep their own codec.
sub('sim.rs','let args = data::decode::<G::Args>(&data::encode(&args)).map_err(|_| SimError::Shape {',"""
        let encoded=data::encode(&args);
        let mut sealed=[0u8;4];
        let wire=if schema.registration.content_ops.is_some() && encoded.len()==4 {
            assert!(crate::content_k::gc_content_setup_word(&encoded,&mut sealed).unwrap());
            sealed.as_slice()
        } else { encoded.as_slice() };
        let args = data::decode::<G::Args>(wire).map_err(|_| SimError::Shape {""")
# The load bridge lends the two canonical words before the stock game
# decoders run. Keep both game callbacks, their order and the seeded fault.
replace('save.rs','        let args = (calls.args)(p.args, &wire)?;', '        #[cfg(debug_assertions)]\n        let content_args =',"""
        let mut words = [0u8; 8];
        let (sealed, current) = if p.content_args.len()==4 && p.args.len()==4 {
            assert!(crate::content_k::gc_content_argument_words(p.content_args,p.args,&mut words).unwrap());
            words.split_at(4)
        } else {
            (p.content_args, p.args)
        };
        let args = (calls.args)(current, &wire)?;
        let content_args = (calls.args)(sealed, &wire)?;
""")
sub('content.rs','    hash(bytes.as_bytes())','    k::gc_content_owned_digest(R::ID,bytes.as_bytes()).unwrap()')
sub('content.rs','Hasher, OrderedMap','OrderedMap')
sub('content.rs','Rc<RefCell<OrderedMap<u64, Rc<[u8]>>>>','Rc<RefCell<Source>>')
sub('content.rs','RefCell::new(OrderedMap::new())','RefCell::new(Source::default())')
sub('content.rs','use crate::registry','use crate::content_k as k;\nuse crate::registry')
replace('content.rs','    /// Each digest','    #[cfg(debug_assertions)]\n    #[doc(hidden)]\n    pub fn add_seeded','}\n'+(here/'source.rs').read_text()+'\nimpl Content {\n')
for spaces in [20,16]:
    prefix='.get(&digest)\n'+' '*spaces
    sub('content.rs',prefix+'.cloned()',prefix+'.map(Rc::<[u8]>::from)')
replace('content.rs','        let mut seen = crate::data::OrderedSet','\n    }\n    Ok(())',"""
        let s=source.0.borrow();
        let digests=digests.collect::<Vec<_>>();
        let mut seen=vec![0;s.directory.len()/6];
        if k::gc_content_check_bytes(&s.directory,&digests,&mut seen).unwrap()!=0 {
            return Err(content_limit());
        }
""")
sub('content.rs','if !trust && encoded.as_bytes() != &*bytes {','if k::gc_content_canonical(&bytes,encoded.as_bytes(),trust).unwrap()!=0 {')
sub('look_rows.rs','if data::encode(&value) != bytes {','if k::gc_content_canonical(bytes,&data::encode(&value),false).unwrap()!=0 {')
replace('authoring.rs','            let mut h = Hasher::new();','\n        }',"""
            crate::content_k::gc_authoring_description_digest(&self.content_bytes(true, false)).unwrap()""")
replace('authoring.rs','            let mut bytes = data::encode(self);','\n        }',"""
            self.content_bytes(true, true)""")
sub('authoring.rs','Field, Fields, Hasher, Shape','Field, Fields, Shape')
(src/'authoring/projection.rs').write_text((here/'description.rs').read_text()+(here/'encode.rs').read_text())
sub('authoring.rs','mod command_value;', 'mod command_value;\n#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]\nmod projection;')
replace('authoring.rs','            let mut d = self.clone();','\n        }',"""
            crate::content_k::gc_authoring_description_digest(&self.content_bytes(false, false)).unwrap()""")

replace('authoring.rs','    fn eligible(listed:', '    pub(super) fn describe', (here/'eligible.rs').read_text())
sub('authoring.rs','pub use described::{','pub use described::{\n    describe_ordinary, describe_resources,')
sub('authoring.rs','        let reg = G::registration();',"""
        build::<G,A>(check, G::registration(), None, None)
    }
""" + (here/'registered.rs').read_text() + """
    fn build<G: Game,A: Authored>(check: bool, reg: crate::Registration, mut args: Option<Shape>, resources: Option<(&crate::List, &[u32])>) -> Result<Description,String> {""")
sub('authoring.rs','            for r in list.resources {',"""
            let bindings = resources.filter(|(bound, _)| std::ptr::eq(*bound, *list));
            for (index,r) in list.resources.iter().enumerate() {""")
sub('authoring.rs','                let node = d.node(&(r.shape)(), (r.about)());',"""
                let node = if let Some((_, bodies)) = bindings {
                    resource_node(&mut d, r.id, *bodies.get(index).ok_or("Missing resource body")?)?
                } else { d.node(&(r.shape)(), (r.about)()) };""")
sub('authoring.rs','            let node = d.node(&shape(), about());',"""
            let shape = if role == Role::Args { args.take().unwrap_or_else(shape) } else { shape() };
            let node = d.node(&shape, about());""")
sub('authoring.rs','!self.tools.iter().any(|t| t.role == Role::Commands)',
    'crate::content_k::gc_authoring_description_commands(&self.tools.iter().map(|t|t.role as u32).collect::<Vec<_>>()).unwrap()')
sub('authoring.rs','let at = 2 * (c.class != Class::Saved) as usize + (c.writer == By::Engine) as usize;',
    'let at=crate::content_k::gc_content_sort((c.class!=Class::Saved) as u32,c.writer==By::Engine,false).unwrap() as usize;')
replace('authoring.rs','            let found = self.nodes.iter().position','\n        }',"""
            let mut p=super::projection::Projection::default();
            p.project_nodes(self.nodes.iter().chain([&node]));
            let mut ends=vec![0;self.nodes.len()];
            let mut raw=vec![0;8*(p.nodes.len()+p.members.len()+p.names.len())+p.text.len()];
            let i=crate::content_k::gc_content_build_intern(&mut p.nodes,&p.names,&p.members,&p.text,&mut ends,&mut raw).unwrap();
            assert!(i as usize<=self.nodes.len());
            if i as usize==self.nodes.len(){self.nodes.push(node);}
            i""")

replace('authoring.rs','            let path = path.into();','\n        }\n        Ok(d)',"""
            let paths=std::iter::once(path).chain(keys.iter().copied()).collect::<Vec<_>>();
            if check && role as u32>=2 {
                let mut wire=Writer::new();
                shape.encode(&mut wire);
                let wire=wire.into_bytes();
                let mut text=String::new();
                let spans=paths.iter().map(|path| {
                    let at=u32::try_from(text.len()).unwrap();
                    text.push_str(path);
                    u64::from(at)|(u64::from(u32::try_from(path.len()).unwrap())<<32)
                }).collect::<Vec<_>>();
                let mut words=vec![0;paths.len()*3];
                let n=crate::content_k::gc_content_checked_tools(role as u32,node,spans[0],&spans[1..],
                    text.as_bytes(),&wire,&mut vec![0;32+8*wire.len()],&mut words).unwrap();
                assert_eq!(n as usize,paths.len());
                let roles=[Role::Args,Role::Input,Role::Params,Role::Row,Role::Look,Role::LookKey];
                for record in words.chunks_exact(3) {
                    let at=record[2] as u32 as usize;
                    let path=text[at..][..(record[2]>>32) as usize].into();
                    d.tools.push(Tool{role:roles[record[0] as usize],node:u32::try_from(record[1]).unwrap(),path});
                }
                continue;
            }
            let handles=(1..paths.len() as u64).collect::<Vec<_>>();
            let mut words=vec![0;paths.len()*3];
            let n=crate::content_k::gc_content_tool_rows(&mut words,role as u32,node,0,&handles).unwrap();
            assert_ne!(n,0);
            let roles=[Role::Args,Role::Input,Role::Params,Role::Row,Role::Look,Role::LookKey];
            for record in words.chunks_exact(3).take(n as usize) {
                d.tools.push(Tool{role:roles[record[0] as usize],node:u32::try_from(record[1]).unwrap(),path:paths[record[2] as usize].into()});
            }""")
sub('authoring.rs','[reg.content.contains(&r.id) as usize]',
    '[(crate::content_k::gc_content_resource_sort(&reg.content,r.id).unwrap()-5) as usize]')

# Keep the persistent window and queue records in the generated layout.
sub('content.rs','collections::VecDeque, ','')
sub('content.rs','queued: VecDeque<(Tick, Resolved)>,','''window: k::GcContentWindow,
    rows: Vec<k::GcContentQueued>,
    roots: Vec<Option<Rc<dyn AnyResource>>>,''')
replace('content.rs','impl Session {','fn supplied_ops()', (here/'session.rs').read_text())
replace('content.rs','                queued: VecDeque::new(),','            Ok(Rc::new(session))',"""
                window:Default::default(),rows:Vec::new(),roots:Vec::new(),
            };
            let plan=hook_plan(schema);
            let mut seeds=initial.iter().map(|v| k::GcContentQueued{
                id:schema.resources[v.slot].id, digest:v.digest,
                slot:v.slot.try_into().unwrap(), ..Default::default()
            }).collect::<Vec<_>>();
            let count=k::gc_content_seeds(&plan,&mut seeds).unwrap();
            assert!(count as usize<=seeds.len());
            seeds.truncate(count as usize);
            #[cfg(debug_assertions)]
            let duplicate=session.source.2;
            #[cfg(not(debug_assertions))]
            let duplicate=false;
            for (tick,id,digest) in pending.content() {
                let value=match session.reuse(id,digest,&seeds,initial,duplicate) {
                    Some(v)=>v,
                    None=>resolve_edit(schema,work,Some(&session.source),id,digest)?,
                };
                session.queue(tick,id,value);
            }
""")
sub('content.rs','Fragment, OrderedMap, Reader','Fragment, Reader')
sub('content.rs','session_mut(&mut sim.content).queue(at, resolved);',
    'session_mut(&mut sim.content).queue(at,sim.world.schema.resources[resolved.slot].id,resolved);')
replace('content.rs','            if session(&**value.as_ref().unwrap())','                #[cfg(debug_assertions)]',"""
            loop {
                let current=session(&**value.as_ref().unwrap());
                let mut next=current.window;
                let r=k::gc_content_take_due(&mut next,&current.rows,world.tick).unwrap();
                if r.kind==0 {return;}
                let session=session_mut(value);
                session.window=next;
                let value=Resolved{slot:r.slot as usize,digest:r.digest,value:session.roots[r.root as usize].take().unwrap()};
""")
replace('content.rs','        if let Some(value) = self.content.as_ref().and_then','        resolve_edit(\n            schema,',"""
        if let Some(value)=self.content.as_ref().and_then(|s|session(&**s).reuse(id,digest,&[],&[],false)) {
            return Ok(value);
        }
""")
replace('content.rs','    let init = schema\n        .registration','    (init.make)(&(),',"""
    let hook=k::gc_content_lookup_hook(&hook_plan(schema),id,false).unwrap();
    let selected=schema.registration.initialisers.get(hook as usize);
    let status=k::gc_content_gate(selected.is_some(),selected.is_some_and(|i|i.supplied),source.is_some(),true,true,true,true).unwrap();
    let name=schema.name(id).unwrap_or("unknown");
    match status {
        496=>return Err(not_content(id,name)),
        495=>return Err(computed(id,name)),
        490=>return Err(source_required(id,name)),
        _=>{}
    }
    let init=selected.unwrap();
""")
replace('content.rs','    let active = starts','\n}',"""
    let plan=hook_plan(schema);
    let starts=starts.iter().flat_map(|&(id,d)|[id,d]).collect::<Vec<_>>();
    let events=pending.content().flat_map(|(t,id,d)|[t.0,id,d]).collect::<Vec<_>>();
    let s=source.map(|s|s.0.borrow());
    let rows=s.as_ref().map_or(&[][..],|s|s.directory.as_slice());
    let mut seen=vec![0;rows.len()/6];
    if k::gc_content_start_budget(source.is_some(),rows,&plan,&starts,&events,&mut seen).unwrap()!=0 {
        return Err(content_limit());
    }
    Ok(())""")
replace('content.rs','fn initialise(', 'pub(crate) fn refuse_pending(', (here/'setup.rs').read_text())
replace('content.rs','    if let Some((_, id, _)) = pending.content().next()', '\n}', """
    let edit=pending.content().next();
    let id=edit.map_or(0, |e|e.1);
    let name=||schema.name(id).unwrap_or("unknown");
    match k::gc_content_pending(&schema.registration.content,id,edit.is_some()).unwrap(){
        495=>Err(computed(id,name())),
        496=>Err(not_content(id,name())),
        _=>Ok(()),
    }""")
sub('content.rs','work.count(|w| w.makers += 1);','charge(work,1,0);')
replace('content.rs','                work.count(|w| {','                let actual = value_digest','                charge(work,2,bytes.len());\n')
sub('content.rs','work.count(|w| w.hashed += bytes.as_bytes().len() as u64);','charge(work,3,bytes.as_bytes().len());')
sub('content.rs','work.count(|w| w.encoded += encoded.as_bytes().len() as u64);','charge(work,4,encoded.as_bytes().len());')
sub('content.rs','if fault == crate::ContentFault::AdmitComputed {',
    '''let state=k::gc_registration_content_seeded(fault as u32,self.supplied_ops.is_some()).unwrap();
        if state.supplied {''')
sub('content.rs','if actual != digest {','if k::gc_content_digest_matches(actual,digest).unwrap()==false {')

# K writes the initializer descriptor. In a dynamic Rust registration the
# hook index is the position in the typed closure table, and the world
# slot is still unknown. A closed K game supplies its actual codec instead.
replace('content.rs','        self.content.push(R::ID);','        self.content_ops = Some(ContentOps',"""
        let mut plan=[0;6];
        let hook=u64::try_from(self.initialisers.len()).unwrap();
        let ok=if supplied {
            k::gc_registration_supplied(&mut plan,R::ID,u32::MAX,u32::MAX,hook)
        } else {
            k::gc_registration_computed(&mut plan,R::ID,u32::MAX,u32::MAX,0,hook)
        }.unwrap();
        assert!(ok);
        self.content.push(plan[0]);
        if plan[2]!=0 {self.supplied_ops=Some(supplied_ops());}
        self.initialisers.insert(plan[5] as usize,Initialiser {
            id:plan[0], supplied:plan[2]!=0, make,
        });
""")
sub('content.rs','        self.supplied_ops = Some(supplied_ops());\n        self.initialiser::<R>(', '        self.initialiser::<R>(')
sub('content.rs','pub fn supplied<R: Resource>(\n        mut self,','pub fn supplied<R: Resource>(\n        self,')
replace('content.rs','                let args = args.downcast_ref::<A>()','                #[cfg(debug_assertions)]',"""
                let argument=args.downcast_ref::<A>();
                if k::gc_content_gate(true,false,false,false,false,argument.is_some(),false).unwrap()!=0 {
                    return Err(wrong_args(R::ID,schema.name(R::ID).expect("registered content")));
                }
                let args=argument.unwrap();
""")
replace('content.rs','                let source = source.ok_or_else','                let mut r = Reader::new(&bytes);',"""
                let bytes=source.zip(digest).and_then(|(s,d)|s.0.borrow().get(&d).map(Rc::<[u8]>::from));
                match k::gc_content_gate(true,true,source.is_some(),digest.is_some(),bytes.is_some(),true,false).unwrap(){
                    490=>return Err(source_required(R::ID,name)),
                    491=>return Err(start_required(R::ID,name)),
                    492=>return Err(missing(R::ID,name,digest.unwrap())),
                    _=>{}
                }
                let digest=digest.unwrap();
                let bytes=bytes.unwrap();
""")


# Record each distinct entry reached by each test thread, including calls from the
# saved-world tests. Record only this group's production bindings. The
# trace is separate from the byte comparison against the native oracle.
import re
abi=Path(os.environ['CONTENT_ABI'])
# Derive the inventory from the installed Rust code, including the
# closed fixture and the Game Data binding. Check every named wrapper.
functions=set()
for file in [*src.rglob("*.rs"),group/"oracle/content.rs",group/"oracle/content_initialisers.rs",group/"oracle/parts.rs",group/"oracle/look_rows.rs"]:
    functions.update(re.findall(r"\b(?:k|content_k|closed_game)::((?:gc|gd)_\w+)\(",file.read_text()))
assert 0<len(functions)<=128
bits={name:i for i,name in enumerate(sorted(functions))}
Path("adapter.entries").write_text("".join(name+"\n" for name in bits))
# For a successful zero status, inject the corresponding refusal.
faults=dict(gc_content_canonical="493",gc_content_check_bytes="1",
            gc_content_start_budget="1",gc_content_restore_blob="8",gc_content_pending="496",
            gc_content_part_header="752",gc_content_gate="490",
            gc_content_readers="1",gc_content_lookup_hook="u32::MAX",
            gc_content_sort="1",gc_content_find="u32::MAX")
seen=set()
def observe(match):
    name=match[2]
    if name not in functions:
        return match[0]
    seen.add(name)
    answer=faults.get(name,'Default::default()')
    skip=f'\n    if super::fault_content_call("{name}",false) {{ return Ok({answer}); }}'
    mark=f'\n    super::observe_content_call("{name}",{bits[name]});'
    replace=f'\n    if super::fault_content_call("{name}",true) {{ return Ok({answer}); }}'
    assert match[3].count("LaserError::from_status(st)?;")==1, name
    body=match[3].replace("LaserError::from_status(st)?;", "LaserError::from_status(st)?;"+mark+replace)
    return match[1]+skip+body
bindings=re.sub(r'^(pub fn ((?:gc|gd)_\w+)\(.*\{)(\n(?:    .*\n)+})', observe, abi.read_text(), flags=re.M)
assert seen==functions, functions-seen
assert 'observe_content_call("gc_content_hash",' in bindings
(src.parent/"traced.rs").write_text(bindings+r'''
fn fault_content_call(name: &'static str, replace: bool) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    static REPLACE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let skip = if replace {
        REPLACE.get_or_init(||std::env::var("GC_CONTENT_REPLACE").unwrap_or_default())
    } else {
        SKIP.get_or_init(||std::env::var("GC_CONTENT_SKIP").unwrap_or_default())
    };
    if skip!="*" && skip!=name {return false;}
    static MARK:std::sync::Once=std::sync::Once::new();
    MARK.call_once(||eprintln!("{} {name}",if replace {"replaced"} else {"skipped"}));
    true
}
fn observe_content_call(name: &'static str, bit: u32) {
    use std::io::Write;
    thread_local! { static SEEN: std::cell::Cell<u128> = const {std::cell::Cell::new(0)}; }
    let mask=1u128<<bit;
    if SEEN.with(|b| b.replace(b.get()|mask)&mask!=0) { return; }
    if std::env::var_os("GC_CONTENT_NEGATIVE").is_some() {return;}
    if let Some(test) = std::thread::current().name() {
        let mut f=std::fs::OpenOptions::new().append(true).create(true)
            .open(concat!(env!("TMPDIR"),"/content.calls")).unwrap();
        let mut line=[0u8;1024];
        let mut cursor=std::io::Cursor::new(&mut line[..]);
        writeln!(cursor,"{test} {name}").unwrap();
        let n=cursor.position() as usize;
        f.write_all(&line[..n]).unwrap();
    }
}
''')

def publish(file, out):
    if not out.is_file() or file.read_bytes()!=out.read_bytes():
        file.replace(out)

publish(src.parent/"traced.rs",abi.parent/"traced.rs")
for file in src.rglob("*.rs"):
    if file.is_file():
        publish(file, root/"game/core/src"/file.relative_to(src))
stage.cleanup()

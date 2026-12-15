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

replace('authoring.rs','        /// The numeric leaf','        /// Lists a game','')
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

sub('look_rows.rs',", Option<Fragment>);",");")
sub('look_rows.rs','#[derive(Clone, Data)]\nstruct ', 'struct ',2)
sub('look_rows.rs','    #[data(owned)]\n','',3)
sub('look_rows.rs','self, fnv1a, refusal::Fragment','self, refusal::Fragment')
sub('look_rows.rs','mod tests {','mod tests {\n    use crate::data::fnv1a;')
sub('look_rows.rs','let id = fnv1a(T::NAME.as_bytes());','let id = k::gd_fnv1a(T::NAME.as_bytes()).unwrap();')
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
            crate::content_k::gc_authoring_description_digest(&self.content_encoding(true)).unwrap()""")
replace('authoring.rs','            let mut bytes = data::encode(self);','\n        }',"""
            let encoded=self.content_encoding(true);
            let mut bytes=vec![0;encoded.len()+8];
            let n=crate::content_k::gc_authoring_description_export(&encoded,&mut bytes).unwrap();
            assert_eq!(n as usize,bytes.len());
            bytes""")
sub('authoring.rs','Field, Fields, Hasher, Shape','Field, Fields, Shape')
(src/'authoring/projection.rs').write_text((here/'description.rs').read_text()+(here/'encode.rs').read_text())
sub('authoring.rs','mod command_value;', 'mod command_value;\n#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]\nmod projection;')
replace('authoring.rs','            let mut d = self.clone();','\n        }',"""
            crate::content_k::gc_authoring_description_digest(&self.content_encoding(false)).unwrap()""")

# Project the source listing without inspecting a game value or calling
# a parameter probe. The diagnostic renderer uses the K witness index.
replace('authoring.rs','        for (role, shape, _, path, _) in &listed[2..]', '\n    }\n\n    pub(super) fn describe', """
        let mut words=Vec::new();
        let mut text=Vec::new();
        for (role,shape,_,path,_) in &listed[2..] {
            let span=u64::from(u32::try_from(text.len()).unwrap()) | (u64::from(u32::try_from(path.len()).unwrap())<<32);
            text.extend_from_slice(path.as_bytes());
            words.extend([*role as u64,matches!(shape(),Shape::Record(_)) as u64,span,words.len() as u64]);
        }
        let status=crate::content_k::gc_authoring_describe(&words,&text).unwrap();
        if status.code==0 {return Ok(());}
        let (role,_,_,path,_)=listed[2+status.first as usize];
        if status.code==1 {
            Err(format!("`{path}` is listed as {} and is not a record; fix: list a record (a struct), or remove it from the game's `authoring::Authored`",what(role)))
        } else {
            Err(format!("`{path}` is listed twice as {}; fix: list it once in the game's `authoring::Authored`",what(role)))
        }""")
sub('authoring.rs','!self.tools.iter().any(|t| t.role == Role::Commands)',
    'crate::content_k::gc_authoring_description_commands(&self.tools.iter().map(|t|t.role as u32).collect::<Vec<_>>()).unwrap()')
sub('authoring.rs','let at = 2 * (c.class != Class::Saved) as usize + (c.writer == By::Engine) as usize;',
    'let at=crate::content_k::gc_content_sort((c.class!=Class::Saved) as u32,c.writer==By::Engine,false).unwrap() as usize;')
replace('authoring.rs','            let found = self.nodes.iter().position','\n        }',"""
            let mut p=super::projection::Projection::default();
            p.project_nodes(self.nodes.iter().chain([&node]));
            let mut ends=vec![0;self.nodes.len()];
            let mut raw=vec![0;8*(p.nodes.len()+p.members.len()+p.names.len())+p.text.len()];
            let i=crate::content_k::gc_content_node_index(&p.nodes,&p.names,&p.members,&p.text,&mut ends,&mut raw).unwrap();
            assert!(i as usize<=self.nodes.len());
            if i as usize==self.nodes.len(){self.nodes.push(node);}
            i""")

replace('authoring.rs','            let path = path.into();','\n        }\n        Ok(d)',"""
            let paths=std::iter::once(path).chain(keys.iter().copied()).collect::<Vec<_>>();
            let handles=(1..paths.len() as u64).collect::<Vec<_>>();
            let mut words=vec![0;paths.len()*3];
            let n=crate::content_k::gc_content_tool_rows(&mut words,role as u32,node,0,&handles).unwrap();
            assert_ne!(n,0);
            let roles=[Role::Args,Role::Input,Role::Params,Role::Row,Role::Look,Role::LookKey];
            for record in words.chunks_exact(3).take(n as usize) {
                d.tools.push(Tool{role:roles[record[0] as usize],node:u32::try_from(record[1]).unwrap(),path:paths[record[2] as usize].into()});
            }""")
sub('authoring.rs','[reg.content.contains(&r.id) as usize]',
    '[(crate::content_k::gc_content_sort(3,false,reg.content.contains(&r.id)).unwrap()-5) as usize]')

# Typed resources live in the host Rc table. The flattened handles let K
# order edits and choose which payload can be reused across a restored log.
replace('content.rs','        let position = self.queued.partition_point','\n        self.queued.insert',"""
        let mut table=Vec::with_capacity((self.queued.len()+1)*5);
        for (t,v) in &self.queued { table.extend([t.0,v.slot as u64,v.digest,v.slot as u64,0]); }
        table.resize(table.len()+5,0);
        let position=k::gc_content_enqueue(&mut table,0,u32::try_from(self.queued.len()).unwrap(),at.0,value.slot as u64,value.digest,u32::try_from(value.slot).unwrap(),0).unwrap() as usize;""")
replace('content.rs','            let mut values = OrderedMap::new();','            Ok(Rc::new(session))',"""
            let plan=hook_plan(schema);
            let mut handles=vec![];
            let mut values=vec![];
            for v in initial {
                let id=schema.resources[v.slot].id;
                if k::gc_content_lookup_hook(&plan,id,true).unwrap()!=u32::MAX {
                    handles.extend([0,id,v.digest,v.slot as u64,0]);
                    values.push(v.clone());
                }
            }
            for (tick,id,digest) in pending.content() {
                #[cfg(debug_assertions)]
                let duplicate=session.source.2;
                #[cfg(not(debug_assertions))]
                let duplicate=false;
                let index=k::gc_content_reuse(&handles,id,digest,duplicate).unwrap();
                let value=if index==u32::MAX {
                    let v=resolve_edit(schema,work,Some(&session.source),id,digest)?;
                    handles.extend([tick.0,id,v.digest,v.slot as u64,0]);
                    values.push(v.clone());
                    v
                } else {values[index as usize].clone()};
                session.queued.push_back((tick,value));
            }
""")
sub('content.rs','Fragment, OrderedMap, Reader','Fragment, Reader')
replace('content.rs','            if session(&**value.as_ref().unwrap())','                let (_, value) = session.queued.pop_front()',"""
            let ticks=session(&**value.as_ref().unwrap()).queued.iter().map(|(t,_)|t.0).collect::<Vec<_>>();
            let due=k::gc_content_position(&ticks,world.tick).unwrap();
            if due==0 {return;}
            let session=session_mut(value);
            for _ in 0..due {
""")
replace('content.rs','            session(&**s)\n                .queued','        }) {',"""
            let queue=&session(&**s).queued;
            let mut handles=Vec::with_capacity(queue.len()*5);
            for (t,v) in queue {handles.extend([t.0,schema.resources[v.slot].id,v.digest,v.slot as u64,0]);}
            let i=k::gc_content_reuse(&handles,id,digest,false).unwrap();
            queue.get(i as usize)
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
    let Some(source)=source else {return Ok(())};
    let plan=schema.registration.initialisers.iter()
        .flat_map(|init|[init.id,0,init.supplied as u64,0,0,0]).collect::<Vec<_>>();
    let starts=starts.iter().flat_map(|&(id,d)|[id,d]).collect::<Vec<_>>();
    let events=pending.content().flat_map(|(t,id,d)|[t.0,id,d]).collect::<Vec<_>>();
    let s=source.0.borrow();
    let mut seen=vec![0;s.directory.len()/6];
    if k::gc_content_check_source(&s.directory,&plan,&starts,&events,&mut seen).unwrap()!=0 {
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

# Record each distinct entry reached by each test thread, including calls from the
# saved-world tests. Record only this group's production bindings. The
# trace is separate from the byte comparison against the native oracle.
import re
abi=Path(os.environ['CONTENT_ABI'])
functions=set()
for name in (group/'join').read_text().splitlines():
    functions.update(re.findall(r'^pub fn (gc_\w+)\(', (group/name).read_text(), re.M))
assert len(functions)<=128
bits={name:i for i,name in enumerate(sorted(functions))}
def observe(match):
    if match[2] not in functions:
        return match[1]
    skip='\n    if super::skip_content_call("'+match[2]+'") { return Ok(Default::default()); }'
    return match[1]+skip+'\n    super::observe_content_call("'+match[2]+'",'+str(bits[match[2]])+');'
bindings=re.sub(r'^(pub fn (gc_\w+)\(.*\{)$', observe, abi.read_text(), flags=re.M)
assert 'observe_content_call("gc_content_hash",' in bindings
(src.parent/"traced.rs").write_text(bindings+r'''
fn skip_content_call(name: &'static str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let skip=SKIP.get_or_init(||std::env::var("GC_CONTENT_SKIP").unwrap_or_default());
    if skip!="*" && skip!=name {return false;}
    static MARK:std::sync::Once=std::sync::Once::new();
    MARK.call_once(||eprintln!("skipped {name}"));
    true
}
fn observe_content_call(name: &'static str, bit: u32) {
    use std::io::Write;
    thread_local! { static SEEN: std::cell::Cell<u128> = const {std::cell::Cell::new(0)}; }
    let mask=1u128<<bit;
    if SEEN.with(|b| b.replace(b.get()|mask)&mask!=0) { return; }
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


def publish(file, out):
    if not out.is_file() or file.read_bytes()!=out.read_bytes():
        file.replace(out)

publish(src.parent/"traced.rs",abi.parent/"traced.rs")
for file in src.rglob("*.rs"):
    if file.is_file():
        publish(file, root/"game/core/src"/file.relative_to(src))
stage.cleanup()

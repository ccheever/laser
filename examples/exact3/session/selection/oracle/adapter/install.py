"""Replace private bodies in a disposable workspace. Never edit the oracle."""
from pathlib import Path
import hashlib, shutil

def piece(name):
    return Path('oracle/adapter',name+'.rs').read_text()

def cut(s,begin,end,new):
    i=s.index(begin)
    return s[:i]+new+'\n'+s[s.index(end,i):]

def selection(s):
    s=cut(s,'#[derive(Default)]','impl<E:',piece('history'))
    s=cut(s,'        let (keys, place, use_id) =','        Ok(Selection::Mounted',piece('scan'))
    s=cut(s,'        let mut matching = uses.calls()', '        Ok(Ok(Some(id)))',piece('rebind'))
    s=cut(s,'        let Some(caller) = &held.call','        let sources = self.authored()?;',"""
        let same=held.use_id.and_then(|id|caller_place(locations,id));
        let fast=k::ses_select_use(held.call.is_some(),changed_graph.is_some(),
            plan_digest==Some(locations.0.plan_digest()),same.as_ref()==held.call.as_ref().map(|c|&c.place),
            held.use_id.map_or(0,|x|x as u64+1)).unwrap();
        if fast>=0 {return Ok(Ok(fast.checked_sub(1).and_then(|n|u32::try_from(n).ok())))}
        let caller=held.call.as_ref().unwrap();""")
    s=cut(s,'        let edits = self','        for (_, shift)',"""
        let cursors=self.source_shifts.iter().map(|(n,_)|*n as u64).collect::<Vec<_>>();
        let edits=k::ses_select_shift(&cursors,recorded.after.1 as u64).unwrap() as usize;""")
    s=cut(s,'        if revision.starts_with','                return Err(refuse(format!',"""
        let current=self.engine.development_locations().and_then(|(table,_)|table.contract_revision());
        let route=k::ses_select_locate(revision.as_bytes(),current.unwrap_or_default().as_bytes()).unwrap();
        if route!=1 {
            if route==2 {""")
    s=cut(s,'                if !self.selection.0.last()', '                    self.selection.push(','''
                let last=self.selection.0.last();
                if k::ses_select_adopt(true,true,last.and_then(|e|e.mount.as_ref())==Some(&identity),
                    last.is_some_and(|e|e.caller_graph==caller_graph),
                    last.is_some_and(|e|e.plan_digest==plan_digest)).unwrap() {''')
    s=s.replace('if current.is_some() {','if k::ses_select_query(1,current.is_some()).unwrap()==3 {')
    s=cut(s,'        if self.seen.presented != expected.presented','            return Err(','''
        let rev=if self.seen.presented==expected.presented {self.authored()?.revision()} else {""};
        if !k::ses_select_read(expected.presented,self.seen.presented,expected.source_revision.as_bytes(),rev.as_bytes()).unwrap() {''')
    s=s.replace('        let file = files','''        match k::ses_select_site(files.len().try_into().unwrap(),site.source.file,
            site.instance.as_ref().map_or(0,|i|i.source.file),site.instance.is_some()).unwrap(){
            1=>return Err("the site's source is absent; reopen the app".into()),
            2=>return Err("the caller's source is absent; reopen the app".into()),
            _=>{}
        }
        let file = files''')
    s=cut(s,'        let texts = match target','    fn shifted_selection',piece('show'))
    s=cut(s,'        if !self\n            .engine\n            .scene()', '            return Err(', """
        let scene=self.engine.scene();
        let rows=scene.iter().map(|item|k::SesSelectNode{
            number:item.node.map_or(0,|n|n as u64+1),site:item.site,
            keys:u32::from(item.keys.as_ref()==Some(&expected.keys)),..Default::default()
        }).collect::<Vec<_>>();
        if !k::ses_select_member(&rows,expected.site,expected.node as u64+1,1).unwrap(){""")
    s=s.replace('let mut identity = sources','let identity = sources').replace(
        '''.ok_or("the declaration's source is absent; reopen the app")?;''',""";
        if k::ses_select_identity(identity.is_some(),selected.node.use_id.is_some(),false).unwrap()==0{
            return Err("the declaration's source is absent; reopen the app".into())
        }
        let mut identity=identity.unwrap();""")
    s=s.replace('.ok_or("the component use has no authored site; reopen the app")?;',""";
            if k::ses_select_identity(true,true,caller.is_some()).unwrap()==2{
                return Err("the component use has no authored site; reopen the app".into())
            }
            let caller=caller.unwrap();""")
    s=cut(s,'        let app = self\n            .app','        let held = self.mounted_identity',"""
        if k::ses_select_style(self.app.is_some(),true,true).unwrap()==3{
            return Err(no_selection("The session holds no app"))
        }
        let app=self.app.as_deref().unwrap();""")
    return s

def style(s):
    s='use ses_bindings as k;\n'+s.replace('//!','//')
    s=cut(s,'    pub(super) fn source_at','    /// A typed edit',piece('replay'))
    s=s.replace('if before.text("app.contract")? != edit.before {','if !k::ses_style_graph(true,before.text("app.contract")?.as_bytes(),edit.before.as_bytes()).unwrap() {')
    s=cut(s,'        let Some(app) = self.app.clone()', '        let place = edit.place()',piece('begin'))
    s=cut(s,'        let staged = match', '        self.source = Some(match',piece('overlay'))
    s=cut(s,'        self.source = Some(match','        self.journal_call_at',"""
        let (status,written)=match &self.source {
            None=>(0,&[][..]), Some(TrackedFile::UnchangedOutside{written,..})=>(1,written.as_slice()),_=>(2,&[][..])
        };
        self.source=Some(match k::ses_style_track(status,edit.before.as_bytes(),written).unwrap(){
            0=>TrackedFile::UnchangedOutside{opened:edit.before.into_bytes(),written:edit.after.into_bytes()},
            1=>{
                let Some(TrackedFile::UnchangedOutside{opened,..})=self.source.take() else{unreachable!()};
                TrackedFile::UnchangedOutside{opened,written:edit.after.into_bytes()}
            }
            _=>TrackedFile::ExternallyChanged
        });
        let source=match k::ses_style_source(edit.argument_replacement.is_some(),edit.declaration.is_some()).unwrap(){
            2=>Some(SourceEdit::Argument(place.clone(),edit.argument_replacement.unwrap())),
            1=>Some(SourceEdit::Declaration(edit.declaration.unwrap())),_=>None
        };""")
    return s

def install(tree,work):
    shutil.copyfile(work/'libpick.a',work/'libsession.a')
    shutil.copyfile(work/'pick.rs',work/'session.rs')
    src=tree/'session/src'
    replacements={'board.rs':piece('board'),
        'selection.rs':selection((src/'selection.rs').read_text()),
        'state/style.rs':style((src/'state/style.rs').read_text())}
    dest=work
    session=tree/"session"
    bindings=session/"ses_bindings"
    bindings.mkdir()
    # Different scratch workspaces share a Cargo target and have the
    # same relative path. Key the package as well as the link name by
    # its actual inputs, so Cargo cannot reuse a stale build executable.
    archive=dest/"libsession.a"
    generated=dest/"session.rs"
    digest=hashlib.sha256(archive.read_bytes())
    digest.update(generated.read_bytes())
    name="ses_bindings_"+digest.hexdigest()[:32]
    (bindings/"Cargo.toml").write_text(f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
name = "ses_bindings"
path = "lib.rs"
""")
    from .bypass import bindings as instrument
    (bindings/"lib.rs").write_text(instrument(generated.read_text()))
    shutil.copyfile(archive,bindings/("lib"+name+".a"))
    (bindings/"build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
""".replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    dependency='ses_bindings = {path = "ses_bindings", package = "'+name+'"}'
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        "[dependencies]\n"+dependency+"\n",1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+f'\n "{name}",'+body[i:]+
        f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')
    for path,body in replacements.items():
        (src/path).write_text(body)

def reset(tree,source):
    """Restore only the files this overlay writes in its private tree."""
    for rel in ('Cargo.lock','session/Cargo.toml','session/src/selection.rs','session/src/board.rs',
                'session/src/state_tests.rs','session/src/state/style.rs'):
        path=tree/rel
        original=source/rel
        if path.read_bytes()!=original.read_bytes():
            shutil.copyfile(original,path)
    bindings=tree/'session/ses_bindings'
    if bindings.exists():
        shutil.rmtree(bindings)

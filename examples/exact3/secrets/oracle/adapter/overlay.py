"""Replace selected bodies in a scratch copy. Keep the pin's tests byte-identical."""
from pathlib import Path
import shutil
import re

here=Path(__file__).resolve().parent

def replace(s, old, new, count=1):
    assert s.count(old)==count,old
    return s.replace(old,new)

def region(s, start, end, new):
    i=s.index(start)
    j=s.index(end,i)
    return s[:i]+new+s[j:]

def library(s):
    s=replace(s,'use std::collections::{BTreeMap, BTreeSet};','''#[allow(unused_imports,dead_code)]
mod k {include!(env!("SECRETS_RS"));}''')
    s=region(s,'#[cfg(not(test))]\ntype RecordName','/// Ephemeral', (here/'records.rs').read_text()+'\n')
    rules=(here.parent.parent/"error.lsrk").read_text()
    prefixes=re.findall(r'^const sec_\w+: Slice\[u8\]=b("secret .*")$',rules,re.M)
    assert len(prefixes)==6
    static="const PREFIXES: [&str;6]=["+",".join(prefixes)+"];\n"
    s=region(s,'impl SecretError {','impl std::error::Error',static+(here/'error.rs').read_text()+'\n')
    s=region(s,'/// Validate secret names','/// How long a waiting lease','')
    wait=re.search(r'const sec_WAIT_SECONDS: u64=(\d+)',rules)[1]
    s=replace(s,'Duration::from_secs(2);',f'Duration::from_secs({wait});')
    s=replace(s,'if error.kind() == io::ErrorKind::InvalidData {','if k::sec_io(error.kind()==io::ErrorKind::InvalidData).unwrap()==4 {')
    s=region(s,'    loop {','#[cfg(test)]\nmod memory_tests;', (here/'poll.rs').read_text()+'\n')
    s=region(s,'    fn check_unlocked(', '\n}\n\nimpl TypedBackend for MemoryBackend', (here/'memory.rs').read_text())
    s=region(s,'        let guard = match self.lease.try_lock()', '        Ok(MemoryLease {','        let guard=attempt_guard(&self.lease,false)?.unwrap();\n')
    s=region(s,'        drop(self.store.backend.check_unlocked()?);','\n    }', '''        self.store.backend.operate(&self.store.credentials,name,true,value,Some(permit)).map(|r|r.0)''')
    s=replace(s,'Arc<Mutex<BTreeSet<String>>>','Arc<Records>',2)
    s=replace(s,'flights.remove(&self.name);','flights.write(&self.name,None,false).expect("release");')
    s=region(s,'        if !flights.insert','        let flights = self.flights.clone()', '        flights.write(name,Some(""),true)?;\n')
    return s[:s.index('    let cleaned = strip_xml_comments')] + '''    match k::sec_backup(xml.as_bytes()).map_err(store_error)? {
        0=>Ok(()),
        2=>Err(SecretError::Unavailable(reason(2))),
        _=>Err(SecretError::Unavailable(reason(3))),
    }
}
'''

def prepare(rust,work):
    root=work/"integration"
    root.mkdir(exist_ok=True)
    for path in rust.iterdir():
        dest=root/path.name
        if path.name in ("secrets","target",".git"):continue
        if not dest.exists():dest.symlink_to(path)
    dest=root/"secrets"
    shutil.copytree(rust/"secrets",dest,dirs_exist_ok=True)
    for relative,fn in [("lib.rs",library),("desktop.rs",desktop),("file.rs",file),("file/oauth.rs",oauth),("file/directory.rs",directory)]:
        path=dest/"src"/relative
        path.write_text(fn(path.read_text()))
    for src in (rust/"secrets").rglob("*.rs"):
        if "tests" in str(src.relative_to(rust)) or src.name=="seeded.rs":
            assert src.read_bytes()==(root/src.relative_to(rust)).read_bytes()
    (dest/"build.rs").write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("TMPDIR").unwrap());
        for name in ["sec","records","trail","held"]{
            println!("cargo:rustc-link-lib=static={name}");
            println!("cargo:rerun-if-changed={}/lib{name}.a",std::env::var("TMPDIR").unwrap());
        }
    }''')
    return root

def desktop(s):
    s=replace(s,'use sha2::{Digest, Sha256};','')
    s=region(s,'impl SecretScope {','/// Probe result',(here/'desktop.rs').read_text()+'\n')
    s=region(s,'#[cfg(unix)]\nfn write_atomic_private_in(', '#[cfg(not(unix))]\nfn write_atomic_private_in(', '')
    s=region(s,'impl ChecksummedSlot {','/// Journaled','')
    s=replace(s,'struct ChecksummedSlot {','#[cfg(test)]\nstruct ChecksummedSlot {')
    s=replace(s,'use std::collections::BTreeMap;', '#[cfg(test)]\nuse std::collections::BTreeMap;')
    i=s.index('    match rustix::fs::openat(',s.index('fn open_nofollow_read_in('))
    s=s[:i]+(here/'open_read.rs').read_text()+s[s.index('\n}',i):]
    i=s.rindex('    fn read_slot_in(')
    s=s[:i]+s[s.index('    pub fn read_journal',i):]
    s=region(s,"        text.lines()","\n    }\n}",(here/"journal.rs").read_text())
    start=s.rindex('    pub fn read_secret(&self, name:')
    return s[:start]+s[s.index('    pub fn fallback_journal',start):]

def file(s):
    s=region(s,'#[cfg(unix)]\n#[derive(Default, PartialEq, Eq)]\nstruct SymlinkTraversal', '    let mut remaining = path.to_owned();', (here/'trail.rs').read_text()+"""
#[cfg(unix)]
fn symlink_traversal(path:&Path,canonical:&Path,trace:&mut SymlinkTraversal,replay:bool)->io::Result<()> {
    use std::path::Component;
""")
    s=region(s,'                        trace\n                            .detours', '                        resolved.pop();','                        trace.note(&resolved,None,path_identity(&resolved)?,replay)?;\n')
    s=replace(s,'if trace.links.len() == 40 {','if trace.0.link_room(0,replay).map_err(trace_error)?==0 {')
    s=replace(s,'trace.links.push((next, target, unix_identity(&metadata)));','trace.note(&next,Some(&target),unix_identity(&metadata),replay)?;')
    s=replace(s,'    Ok(trace)\n}', '    Ok(())\n}')
    s=region(s,'    match fs::symlink_metadata(path) {','\n}\n\nfn create_private_dir', '''    let kind=match fs::symlink_metadata(path) {
        Err(e) if e.kind()==io::ErrorKind::NotFound => 0,
        Err(e)=>return Err(e),
        Ok(meta) if meta.is_file()=>1,
        Ok(meta) if meta.is_dir()=>2,
        Ok(_)=>3
    };
    match crate::k::sec_entry(kind,directory).unwrap() {
        0=>Ok(false),1=>Ok(true),
        _=>Err(io::Error::other("secret storage requires a directory or regular file at the expected path"))
    }''')
    s=region(s,'    let mut ancestors = path.ancestors()', '\n}\n\nfn confirm_ancestry', (here/'missing.rs').read_text())
    s=region(s,'    for suffix in 0..64 {', '        match dir.open_stage(&stage)', '''    let mut buffer = [0;96];
    let mut attempt=0;
    loop {
        let n=crate::k::sec_temp(name.as_bytes(),std::process::id(),attempt,&mut buffer).unwrap();
        if n==0 { break }
        let stage=std::str::from_utf8(&buffer[..n as usize]).unwrap().to_owned();
        attempt+=1;
''')

    s=replace(s,'if dir.components().next_back() == Some(std::path::Component::ParentDir) {','if !crate::k::sec_named(dir.as_os_str().as_encoded_bytes()).unwrap() {')
    s=region(s,'    let canonical = path.canonicalize()?;', '\n}\n\nfn sync_ancestry',(here/'ancestry.rs').read_text())
    s=region(s,'        journal\n','        Self { dir, journal }','''        let path=dir.display().to_string();
        let mut dst=vec![0;path.len()+64];
        let n=crate::k::sec_log(path.as_bytes(),&mut dst).unwrap();
        dst.truncate(n as usize);
        journal.lock().unwrap_or_else(|e|e.into_inner()).push(String::from_utf8(dst).unwrap());
''')
    s=region(s,'    match writable {','\n}\n','''    let denied=writable.as_ref().is_err_and(|e|e.kind()==io::ErrorKind::PermissionDenied);
    match crate::k::sec_flush(writable.is_ok(),denied).unwrap(){
        0=>sync(writable?.borrow().file()),
        1=>Ok(()),
        _=>Err(writable.err().unwrap())
    }''')
    s=region(s,'        if !exists {','\n    }\n}',(here/'store.rs').read_text())
    return region(s,'    if let Some(value) = value {','\n}\n\nfn open_staging_file',(here/'stage.rs').read_text())

def oauth(s):
    s=replace(s,'use std::cell::Cell;', (here/'held.rs').read_text())
    s=replace(s,'discard_pending: Cell<bool>,','held: Held,')
    s=replace(s,'    #[cfg(unix)]\n    binding: Vec<u8>,','')
    s=region(s,'    fn check_attachment(&self)', '    fn write_with_discard(', (here/'recheck.rs').read_text()+'\n')

    s=region(s,'        check_name(name)?;\n        let root = &self.backend.dir;', '\n    }\n}',(here/'flight.rs').read_text())
    s=region(s,'    #[cfg(any(\n        all(unix, test)', '    pub(super) fn file_oauth_store','')
    s=region(s,'    #[cfg(not(any(windows, target_vendor', '    pub(super) fn file_oauth_store', '''    pub fn oauth_store(&self)->Result<OAuthFileStore,SecretError>{
        match crate::k::sec_platform(cfg!(windows),cfg!(any(target_vendor="apple",target_os="android"))).map_err(crate::store_error)?{
            0=>self.file_oauth_store(),
            1=>Err(SecretError::Unavailable("file OAuth cannot verify Windows directory ACL isolation; use Credential Manager".into())),
            _=>Err(SecretError::Unavailable("OAuth requires a leased device-only Keychain or Keystore backend".into()))
        }
    }

''')
    s=region(s,'    #[cfg(windows)]\n    pub fn oauth_store','\n}\n\nimpl OAuthFileStore','')
    s=replace(s,'if self.discard_pending.get() {','if self.held.pending(0,false)?==1 {')
    s=replace(s,'self.discard_pending.set(false);','self.held.pending(1,true)?;')
    s=replace(s,'|stage| discard(stage).inspect_err(|_| self.discard_pending.set(true)),','''|stage|{
                let result=discard(stage);
                self.held.pending(2,result.is_ok())?;
                result
            },''')
    s=region(s,"        let mut pin = lock_store", "\n    }\n}",(here/"lease.rs").read_text())
    s=region(s,'    directory.remove(LEASE_STAGE)?;', '\n}\n\nimpl TypedBackend',(here/'attachment.rs').read_text())
    s=region(s,'    let Some((binding_prefix', '        // Only delete', '''    let Ok(mut entries)=parent.candidates(current_name) else {return};
    let mut index=0;
    let mut bytes=Vec::new();
    while let Ok(true)=entries.path(index,&mut bytes) {
        index+=1;
        let Ok(entry)=std::str::from_utf8(&bytes) else {continue};
''')
    return region(s,'                self.confirm_attachment(&mut sync_ancestry)?;', '\n            },\n        )?;', (here/'permit.rs').read_text())

def directory(s):
    s=region(s,'        pub(in crate::file) fn list_prefixed_entries(', '        /// Remove `name` only', (here/'candidates.rs').read_text()+'\n')
    s=region(s,'            self.created\n                .map(|birth|','\n        }', """            self.created.map(|birth| {
                let mut dst=[0;32];
                let n=crate::k::sec_stamp(birth.as_secs(),birth.subsec_nanos(),&mut dst).unwrap();
                std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()
            })""")
    s=region(s,'            self.record_acl_exposure(&file, &exposure)?;','\n        }\n\n        pub(in crate::file) fn file(', (here/'inspect.rs').read_text())
    s=replace(s,'observed.strip_prefix(binding) == Some(b"/")','crate::k::sec_marker(&observed,binding,true).unwrap()')
    s=replace(s,'if observed != binding {','if !crate::k::sec_marker(&observed,binding,false).unwrap() {')
    s=region(s,'                if child != b"."','\n                {','                if crate::k::sec_populated(child,name.as_bytes(),stage.as_bytes()).unwrap()')
    s=replace(s,'if !matches!(entry?.file_name().to_bytes(), b"." | b"..") {','if crate::k::sec_populated(entry?.file_name().to_bytes(),b"",b"").unwrap() {')
    s=replace(s,'let aside = format!("{name}.{suffix}");', """let mut bytes=[0;64];
                let len=crate::k::sec_aside(name.as_bytes(),suffix as u64,&mut bytes).unwrap();
                let aside=std::str::from_utf8(&bytes[..len as usize]).unwrap().to_owned();""")
    s=region(s,'            parent.record_acl_exposure(&self.0, &exposure)?;', '\n        }\n\n        fn has_exposure',(here/'scope.rs').read_text())
    s=region(s,'            if metadata.mode() & 0o7777 != 0o700\n                &&', '                fs::fchmod(&file, PRIVATE)', '            if !crate::k::sec_private(metadata.mode(),deleting.is_some()).unwrap(){\n')
    s=region(s,'        if expected.is_some_and(|identity| unix_identity(&metadata) != identity)', '\n    }\n\n    fn with_permissions', '''        let same=expected.is_none_or(|id|unix_identity(&metadata)==id);
        let owner=metadata.uid()==unsafe {libc::geteuid()};
        match crate::k::sec_repair(metadata.mode(),same,owner).unwrap(){
            1=>Err(moved()),2=>check_owner(metadata.uid()),3=>chmod(PRIVATE),_=>Ok(())
        }''')
    s=region(s,'            let mut admit = ||', '\n        }\n\n        fn inspect_credentials',(here/'recovery.rs').read_text())
    s=replace(s, 'if metadata.mode() & 0o022 != 0 {','if !crate::k::sec_parent(metadata.mode()).unwrap() {')
    s=region(s,'            format!(\n                ".oauth-exposed~', '\n        }', '''            let mut dst=[0;48];
            let n=crate::k::sec_exposure(self.identity.device,self.identity.index,&mut dst).unwrap();
            std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()''')
    s=replace(s,'mode & 0o122 == 0o100','crate::k::sec_search(mode).unwrap()')
    s=replace(s,'mode.into() & 0o1077 != 0','crate::k::sec_exposed(mode.into()).unwrap()')
    s=replace(s,'if metadata.nlink() != 1 {','''let status=crate::k::sec_leaf(metadata.nlink(),metadata.mode()).unwrap();
        if status==1 {''')
    s=replace(s,'if metadata.mode() & 0o7777 != 0o600 {','if status==2 {')
    s=region(s,'            // Legacy and incomplete','\n        }','''            let stamp=exposure.creation_stamp().unwrap_or_default();
            Ok(crate::k::sec_history(&observed,stamp.as_bytes()).unwrap())''')
    s=replace(s,'let working = PRIVATE | Mode::SVTX;', '''let working=Mode::from_raw_mode(crate::k::sec_protect(original.as_raw_mode() as u32,false,false).unwrap() as _);''')
    s=region(s,'        let restored = if populated','        if restored != working', '''        let restored=Mode::from_raw_mode(crate::k::sec_protect(original.as_raw_mode() as u32,true,populated).unwrap() as _);
''')
    return s

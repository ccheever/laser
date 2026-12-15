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
    s=region(s,'        if Instant::now() >= deadline','\n    }\n}', '''        let expired=Instant::now() >= deadline;
        let ns=deadline.saturating_duration_since(Instant::now()).as_nanos();
        let sleep=k::sec_wait(expired,ns.try_into().unwrap_or(u64::MAX)).map_err(store_error)?;
        if sleep==u64::MAX {return Err(SecretError::Busy)}
        std::thread::sleep(Duration::from_nanos(sleep));''')
    s=replace(s,'if *locked {','if k::sec_access(*locked,true).map_err(store_error)?==1 {')
    s=replace(s,'if !permit() {','if k::sec_access(false,permit()).map_err(store_error)?==2 {')
    s=region(s,'        Ok(records','\n    }','''        records.lock().unwrap_or_else(|e| e.into_inner()).read(name)''')
    s=region(s,'        let mut map = records','\n    }','''        records.lock().unwrap_or_else(|e| e.into_inner()).write(name,value,false)''')
    s=replace(s,'Arc<Mutex<BTreeSet<String>>>','Arc<Records>',2)
    s=replace(s,'flights.remove(&self.name);','flights.write(&self.name,None,false).expect("release");')
    s=region(s,'        if !flights.insert','        let flights = self.flights.clone()', '        flights.write(name,Some(""),true)?;\n')
    s=region(s,'    let cleaned = strip_xml_comments','    if valid {','''    let mut tmp=vec![0;xml.len()];
    let status=k::sec_backup(xml.as_bytes(),&mut tmp).map_err(store_error)?;
    if status==2 {
        return Err(SecretError::Unavailable(
            "Android backup configuration contains an unterminated XML comment".into()));
    }
    let valid=status==0;
''')
    return s[:s.index('fn strip_xml_comments')]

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
        for name in ["sec","records"]{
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
    i=s.rindex('    fn read_slot_in(')
    s=s[:i]+s[s.index('    pub fn read_journal',i):]
    s=region(s,"        text.lines()","\n    }\n}",(here/"journal.rs").read_text())
    start=s.rindex('    pub fn read_secret(&self, name:')
    return s[:start]+s[s.index('    pub fn fallback_journal',start):]

def file(s):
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
    s=region(s,'        check_name(name)?;\n        let root = &self.backend.dir;', '\n    }\n}',(here/'flight.rs').read_text())
    s=region(s,'    #[cfg(not(any(windows, target_vendor', '    #[cfg(any(\n        all(unix, test)', '''    pub fn oauth_store(&self)->Result<OAuthFileStore,SecretError>{
        match crate::k::sec_platform(cfg!(windows),cfg!(any(target_vendor="apple",target_os="android"))).map_err(crate::store_error)?{
            0=>self.file_oauth_store(),
            1=>Err(SecretError::Unavailable("file OAuth cannot verify Windows directory ACL isolation; use Credential Manager".into())),
            _=>Err(SecretError::Unavailable("OAuth requires a leased device-only Keychain or Keystore backend".into()))
        }
    }

''')
    s=region(s,'    #[cfg(windows)]\n    pub fn oauth_store','\n}\n\nimpl OAuthFileStore','')
    s=replace(s,'if self.discard_pending.get() {','if crate::k::sec_pending(0,self.discard_pending.get(),false).unwrap()==1 {')
    s=replace(s,'self.discard_pending.set(false);','self.discard_pending.set(crate::k::sec_pending(1,true,true).unwrap()==3);')
    s=replace(s,'|stage| discard(stage).inspect_err(|_| self.discard_pending.set(true)),','''|stage|{
                let result=discard(stage);
                self.discard_pending.set(crate::k::sec_pending(2,self.discard_pending.get(),result.is_ok()).unwrap()==3);
                result
            },''')
    s=region(s,"        let mut pin = lock_store", "\n    }\n}",(here/"lease.rs").read_text())
    s=region(s,'    directory.remove(LEASE_STAGE)?;', '\n}\n\nimpl TypedBackend',(here/'attachment.rs').read_text())
    s=region(s,'    let Some((binding_prefix', '        // Only delete', '''    let [prefix,suffix]=FLIGHT_FILE;
    let Ok(entries)=parent.list_prefixed_entries(prefix,suffix) else{return};
    for entry in entries {
        if !crate::k::sec_prune(current_name.as_bytes(),entry.as_bytes()).unwrap_or(false) {continue}
''')
    return region(s,'                self.confirm_attachment(&mut sync_ancestry)?;', '\n            },\n        )?;', (here/'permit.rs').read_text())

def directory(s):
    s=region(s,'            parent.record_acl_exposure(&self.0, &exposure)?;', '\n        }\n\n        fn has_exposure',(here/'scope.rs').read_text())
    s=region(s,'            if metadata.mode() & 0o7777 != 0o700\n                &&', '                fs::fchmod(&file, PRIVATE)', '            if !crate::k::sec_private(metadata.mode(),deleting.is_some()).unwrap(){\n')
    s=region(s,'        if expected.is_some_and(|identity| unix_identity(&metadata) != identity)', '\n    }\n\n    fn with_permissions', '''        let same=expected.is_none_or(|id|unix_identity(&metadata)==id);
        let owner=metadata.uid()==unsafe {libc::geteuid()};
        match crate::k::sec_repair(metadata.mode(),same,owner).unwrap(){
            1=>Err(moved()),2=>check_owner(metadata.uid()),3=>chmod(PRIVATE),_=>Ok(())
        }''')
    s=replace(s,'Ok(CredentialDirectory::Exposed(exposure, _pin)) if expected.is_none() => {','Ok(CredentialDirectory::Exposed(exposure, _pin)) if crate::k::sec_admit(expected.is_some(),1).unwrap()==2 => {')
    s=replace(s,'error.kind() == io::ErrorKind::NotFound && expected.is_none() => None,','error.kind() == io::ErrorKind::NotFound && crate::k::sec_admit(expected.is_some(),2).unwrap()==3 => None,',2)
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

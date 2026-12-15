"""Replace selected bodies in a scratch copy. Keep the pin's tests byte-identical."""
from pathlib import Path
import shutil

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
    s=replace(s,'if exact_grants::valid_name(name) {','if k::sec_name(name.as_bytes(),false).map_err(store_error)?==0 {')
    s=replace(s,"check_name(name)?;\n    if name.starts_with('.') {", '''let code=k::sec_name(name.as_bytes(),true).map_err(store_error)?;
    if code==1 {return check_name(name)}
    if code==2 {''')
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
    s=region(s,'        let mut hasher','\n    }','''        digest(&serde_json::to_vec(entries).unwrap(),Some(seq))''')
    s=replace(s,'format!("{:x}", Sha256::digest(target_name.as_bytes()))','digest(target_name.as_bytes(),None)')
    s=region(s,'        match (s0, s1)','\n    }','''        let tag=|raw:bool,s:&Option<ChecksummedSlot>| if s.is_some(){2}else{u32::from(raw)};
        let seq=|s:&Option<ChecksummedSlot>|s.as_ref().map_or(0,|a|a.seq);
        let slot=match k::sec_latest(tag(raw0,&s0),tag(raw1,&s1),seq(&s0),seq(&s1)).map_err(trap)?{
            0=>s0.unwrap(),
            1=>s1.unwrap(),
            2=>return Ok((0,BTreeMap::new())),
            _=>return Err(SecretStoreError::Corrupted{reason:"both checksummed secret slots are corrupted".into()}),
        };
        Ok((slot.seq,slot.entries))''')
    start=s.rindex('    pub fn read_secret(&self, name:')
    return s[:start]+s[s.index('    pub fn fallback_journal',start):]

def file(s):
    s=region(s,'        if !exists {','\n    }\n}',(here/'store.rs').read_text())
    return region(s,'    if let Some(value) = value {','\n}\n\nfn open_staging_file',(here/'stage.rs').read_text())

def oauth(s):
    s=region(s,'    directory.remove(LEASE_STAGE)?;', '\n}\n\nimpl TypedBackend',(here/'attachment.rs').read_text())
    s=region(s,'    let Some((binding_prefix', '        // Only delete', '''    let [prefix,suffix]=FLIGHT_FILE;
    let Ok(entries)=parent.list_prefixed_entries(prefix,suffix) else{return};
    for entry in entries {
        if !crate::k::sec_prune(current_name.as_bytes(),entry.as_bytes()).unwrap_or(false) {continue}
''')
    return region(s,'                self.confirm_attachment(&mut sync_ancestry)?;', '\n            },\n        )?;', (here/'permit.rs').read_text())

def directory(s):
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

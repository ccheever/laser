"""Replace the supported bodies in the disposable Cargo workspace only."""
from pathlib import Path
import re,shutil

def replace(text,name,body):
    match=re.search(r'(?m)^( *)[^\n]*?\bfn '+name+r'(?:<|\()',text)
    assert match,name
    indent=match[1]
    begin=text.index('{',match.end())
    end=text.index('\n'+indent+'}',begin)
    return text[:begin+1]+'\n'+body+text[end:]

def install(base):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_storage.rs')
    shutil.copyfile(Path(__file__).with_name('installer.rs'),src/'installer.rs')
    shutil.copyfile(Path(__file__).with_name('resolver.rs'),src/'xtc_resolver.rs')
    with (src/'lib.rs').open('a') as f:f.write('\n#[cfg(unix)]\nmod xtc_storage;\n#[cfg(unix)]\nmod xtc_resolver;\n')
    s=(src/'local.rs').read_text()
    ops={
      'directory':('parent','name',5,'0','"toolchain.origin-invalid"','"toolchain.origin-invalid"','Ok(loan.unwrap().file.unwrap())'),
      'regular':('parent','name',3,'0','unavailable','invalid','let loan=loan.unwrap(); Ok((loan.file.unwrap(),loan.metadata.unwrap()))'),
      'open_confined':('root','relative',4,'0','unavailable','invalid','let loan=loan.unwrap(); Ok((loan.file.unwrap(),loan.metadata.unwrap()))'),
      'read_confined_held':('root','relative',0,'limit','"toolchain.io"','invalid','Ok(loan.map(|x|(x.bytes,x.metadata.unwrap())))'),
      'read_confined':('root','relative',1,'limit','unavailable','invalid','Ok(loan.unwrap().bytes)'),
      'read_app_at':('parent','path',2,'0','"toolchain.app-invalid"','"toolchain.app-invalid"','let loan=loan.unwrap(); Ok((loan.bytes,loan.metadata.unwrap()))'),
    }
    for name,(root,path,kind,limit,missing,bad,result) in ops.items():
        body=f'''    let loan=crate::xtc_storage::drive({root},{path},{kind},{limit},{missing},{bad},|_,_|{{}})?;
    {result}'''
        s=replace(s,name,body)
    # The original optional and bounded helpers are unreachable after these replacements.
    for name in ('open_optional','optional_regular','bounded'):
        s=replace(s,name,'    unreachable!("bypassed Rust '+name+'")')
    s=replace(s,'located','    crate::xtc_storage::observe();\n    crate::xtc::xtc_local_located(origin.as_bytes()).unwrap()')
    s=replace(s,'require_origin','''    use std::os::unix::ffi::OsStrExt;
    let bytes=origin.as_os_str().as_bytes();
    let ok=crate::xtc::xtc_local_require_origin(bytes,cfg!(debug_assertions),airgapped).unwrap();
    crate::xtc_storage::observe();
    if ok {Ok(())} else {Err(refuse("toolchain.origin-invalid",crate::xtc_storage::reason(13,origin,"",0)))}''')
    s=replace(s,'record','    crate::xtc_storage::record(origin,cache)')
    s=replace(s,'keep','    crate::xtc_storage::keep(origin.as_ref(),cache,app)')
    s=replace(s,'checked','''    use std::os::unix::ffi::OsStrExt;
    let path=crate::xtc_storage::keep_name(app,4,std::time::Duration::ZERO);
    let Ok(Some(read))=crate::xtc_storage::drive(CWD,&path,9,0,"","",|_,_|{}) else {return false};
    let (a,b)=(origin.as_bytes(),cache.as_os_str().as_bytes());
    let mut scratch=vec![0;crate::xtc::xtc_local_record_bound(a,b).unwrap() as usize];
    crate::xtc::xtc_local_checked(a,b,&read.bytes,&mut scratch).unwrap()''')
    s=replace(s,'confirm','''        for (path,expected) in &self.0 {
            let (d,i)=expected.unwrap_or_default();
            let actual=expected.and_then(|_|identity(path).ok().flatten());
            let (v,n)=actual.unwrap_or_default();
            let same=crate::xtc::xtc_local_confirm(expected.is_some(),d,i,actual.is_some(),v,n,false).unwrap();
            crate::xtc_storage::observe();
            if !same {return Err(refuse("toolchain.directory-changed",CHANGED))}
        }
        Ok(())''')
    s=replace(s,'holds','''        let expected=self.0[index].1;
        let actual=held.metadata().ok().map(|m|(m.dev(),m.ino()));
        let (d,i)=expected.unwrap_or_default();
        let (v,n)=actual.unwrap_or_default();
        let same=crate::xtc::xtc_local_confirm(expected.is_some(),d,i,actual.is_some(),v,n,true).unwrap();
        crate::xtc_storage::observe();
        same.then_some(()).ok_or_else(||refuse("toolchain.directory-changed",CHANGED))''')
    s=replace(s,'resolve_cache','    crate::xtc_resolver::resolve(path)')
    s=replace(s,'entered','    crate::xtc_resolver::entered(spelt)')
    s=replace(s,'separate','''    crate::xtc_storage::observe();
    crate::xtc_resolver::separate(directories,nested).map(Places)''')
    s=replace(s,'apart','''    crate::release::observe("resolve","origin",1);
    crate::xtc_storage::observe();
    crate::xtc_resolver::apart(origin,at,app,warm)''')
    (src/'local.rs').write_text(s)
    s=(src/'cache.rs').read_text()
    for name,kind,tail in [('lock',8,'Ok(loan.unwrap().file.unwrap())'),('lock_existing',7,'Ok(loan.map(|x|x.file.unwrap()))')]:
        s=replace(s,name,f'''    let loan=crate::xtc_storage::drive(rustix::fs::CWD,cache,{kind},0,"toolchain.io","toolchain.io",|_,_|{{}})?;
    {tail}''')
    s=replace(s,'names','''    fn keys<T>(map:&BTreeMap<String,T>)->Vec<u8>{
        let mut v=Vec::new();
        for key in map.keys(){v.extend_from_slice(&(key.len() as u32).to_le_bytes());v.extend_from_slice(key.as_bytes());}
        v
    }
    let a=keys(held);let b=keys(pinned);
    let tag=crate::xtc::xtc_cache_names(&a,&b).unwrap();
    crate::xtc_storage::observe();
    let (buf,reason)=match tag>>32{0=>return Ok(()),1=>(&a,"is extra"),2=>(&b,"is absent"),_=>unreachable!()};
    let p=tag as u32 as usize;
    let n=u32::from_le_bytes(buf[p..p+4].try_into().unwrap()) as usize;
    Err(differs(std::str::from_utf8(&buf[p+4..p+4+n]).unwrap(),reason))''')
    s=replace(s,'write_private','''    crate::xtc_storage::install(3,path,path,"",bytes,false,false,false).map(|_|())''')
    s=replace(s,'write_files','''    for (name,(content,exec)) in files {
        crate::xtc_storage::install(4,&root.join(name),root,"",&content,false,false,exec)?;
    }
    Ok(())''')
    s=replace(s,'stage','''    crate::xtc_storage::install(0,cache,cache,hash,&[],false,false,false).map(|x|x.1)''')
    s=replace(s,'publish','''    crate::xtc_storage::install(1,stage,directory,"",&[],false,false,false).map(|x|x.0)''')
    s=replace(s,'restamp','''    let marker=serde_json::to_vec(&complete).map_err(io)?;
    crate::xtc_storage::install(2,root.parent().expect("in a cache"),root,&complete.hash,&marker,held,durable,false).map(|_|())''')
    start=s.index('    let kept = |s: &Stamp|')
    end=s.index('\n}',start)
    s=s[:start]+'''    let raw=|s:&Stamp|[s.bytes,s.mode as u64,s.modified.0 as u64,s.modified.1 as u64,s.changed.0 as u64,s.changed.1 as u64,s.device,s.inode];
    Ok(marker.hash==hash && marker.files.values().zip(files.values()).all(|(a,b)|crate::xtc::xtc_cache_stamp(&raw(a),&raw(b)).unwrap()))'''+s[end:]
    start=s.index('        let stale = entry')
    end=s.index('            let _ = fs::remove_dir_all(entry.path());',start)
    s=s[:start]+'''        let elapsed=entry.metadata().and_then(|m|m.modified()).ok().and_then(|t|t.elapsed().ok());
        let age=elapsed.map(|v|v.as_secs()).unwrap_or_default();
        if crate::xtc::xtc_cache_stale(name.as_bytes(),age,elapsed.is_some()).unwrap() {
'''+s[end:]
    s=s.replace('serde_json::to_vec(&complete).map_err(io)?','marker_encode(&complete)')
    s=s.replace('serde_json::to_vec(&marker).map_err(io)?','marker_encode(&marker)')
    s=s.replace('serde_json::from_slice(&bytes).ok()', 'marker_decode(&bytes)')
    s=s.replace('serde_json::from_slice(&read).map_err(|_| refuse(', 'marker_decode(&read).ok_or_else(|| refuse(')
    s=s.replace('digest(&files[','cache_digest(&files[').replace('digest(&bytes)','cache_digest(&bytes)')
    s=s.replace('#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]','#[derive(Debug, PartialEq, Eq)]')
    s=s.replace('#[derive(Serialize, Deserialize)]','').replace('#[serde(default)]','')
    s+='\n'+Path(__file__).with_name('marker.rs').read_text()
    (src/'cache.rs').write_text(s)

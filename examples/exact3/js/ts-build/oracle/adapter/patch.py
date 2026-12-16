"""Route individual bodies in a disposable copy. Never rewrite test inputs."""
from pathlib import Path

def body(s,signature,replacement):
    start=s.index(signature)
    prefix=s[:s.index('{',start)+1]
    indent=s[s.rfind('\n',0,start)+1:start]
    assert not indent.strip()
    return prefix+'\n'+replacement+s[s.index('\n'+indent+'}',len(prefix)):]

def patch(src):
    here=Path(__file__).parent
    for name in ['define','collected']:
        (src/(name+'.rs')).write_bytes((here/(name+'.rs')).read_bytes())
    p=src/'admit.rs'
    s=p.read_text()
    p.write_text((here/'admit.rs').read_text()+s[s.index('use oxc_allocator'):s.index('use serde::Deserialize')]+'use std::ops::Range;\n'+s[s.index('struct IntlVisitor'):])
    p=src/'lib.rs'
    s=p.read_text()
    s=body(s,'fn node_module_pkg(','''    let row=ts_k_ffi::policy::ffi::ts_package(path.as_bytes()).unwrap();
    (row!=0).then(||format!("node_modules/{}",&path[(row>>32) as usize..row as u32 as usize]))''')
    s=body(s,'fn sha256_hex(','''    let mut out=[0;64];
    assert_eq!(ts_k_ffi::policy::ffi::ts_digest(bytes,&mut out).unwrap(),64);
    String::from_utf8(out.to_vec()).unwrap()''')
    s=s.replace('let mut hash = Sha256::new();\n    std::io::copy(&mut fs::File::open(binary)?, &mut hash)?;', 'let sha256=sha256_hex(&fs::read(binary)?);').replace('sha256: format!("{:x}", hash.finalize()),','sha256,').replace('use sha2::{Digest, Sha256};','')
    s=body(s,'pub fn resolve()',r'''        let mut op=0;
        let mut found=false;
        let mut dir=PathBuf::new();
        let rel=Path::new("exact/ts-tools").join(TOOLS_CACHE_SUBDIR);
        loop {
            op=ts_k_ffi::policy::ffi::ts_tools(op,found).unwrap();
            if op==6 {return Self::resolve_in(&dir)}
            if op==10 {return Err(missing_tools("no cache directory"))}
            if op==5 {found=dir.is_dir();continue}
            let key=[TOOLS_DIR_ENV,"XDG_CACHE_HOME","HOME","USERPROFILE"][(op-1) as usize];
            let value=env::var(key).unwrap_or_default();
            found=!value.is_empty();
            dir=PathBuf::from(value);
            if op>=3 {dir.push(".cache")}
            if op>=2 {dir.push(&rel)}
        }''')
    s=body(s,'pub fn resolve_in(',r'''        let mut op=6;
        let mut bundler=PathBuf::new();
        loop{
            let name=["bin/esbuild","lib/tsc","bin/tsc"][(op-6) as usize];
            let path=dir.join(name).with_extension(env::consts::EXE_EXTENSION).canonicalize().ok().filter(|p|p.is_file());
            op=ts_k_ffi::policy::ffi::ts_tools(op,path.is_some()).unwrap();
            match op {
                7=>bundler=path.unwrap(),
                8=>(),
                9=>return Ok(Self{bundler,checker:path.unwrap()}),
                _=>return Err(missing_tools(&format!("missing {} under {}",if op==11 {"bin/esbuild"}else{"lib/tsc or bin/tsc"},dir.display())))
            }
        }''')
    p.write_text(s)
    p=src/'check.rs'
    s=body(p.read_text(),'fn byte_column(','''    ts_k_ffi::policy::ffi::ts_column(row.as_bytes(),utf16_column).unwrap()''')
    s=s[:s.index('    if small {')]+'''    let flags=ts_k_ffi::policy::ffi::ts_schedule(small,
        std::thread::available_parallelism().map_or(0,|n|n.get() as u32),
        std::env::var_os("GOMAXPROCS").is_some(),std::env::var_os("GOGC").is_some(),
        std::env::var_os("GOMEMLIMIT").is_some()).unwrap();
    if flags&1!=0 {command.env("GOMAXPROCS","4");}
    if flags&2!=0 {command.env("GOGC","1000").env("GOMEMLIMIT","128MiB");}
'''+s[s.index('    let out = output('):]
    p.write_text(s)
    p=src/'local.rs'
    s=body(p.read_text(),'pub(super) fn binding(','''    ts_k_ffi::policy::ffi::ts_binding(path.as_bytes()).unwrap()''')
    s=s.replace('mod bytes;', (here/'schema.rs').read_text()).replace('use std::fmt::Write;','')
    p.write_text(s[:s.index('pub(super) fn stage(')]+(here/'browser.rs').read_text())
    p=src/'snapshot.rs'
    s=body(p.read_text(),'pub(super) fn account(','''        self.bytes=k::ts_add(self.bytes, bytes as u64).unwrap();''')
    s=body(s,'pub(super) fn small(','''        k::ts_small(self.bytes,declarations as u64,harness as u64,self.expands_types).unwrap()''')
    s=s.replace('self.work.bytes.saturating_add(copied)','k::ts_add(self.work.bytes,copied).unwrap()')
    s=body(s,'fn is_reserved_top_level(','''    k::ts_reserved(rel.as_os_str().as_encoded_bytes()).unwrap()''')
    s=body(s,'fn normalize_relative(','''    use std::os::unix::ffi::OsStringExt;
    let bytes=path.as_os_str().as_encoded_bytes();
    let mut dst=vec![0;bytes.len()];
    let n=k::ts_normalize(bytes,&mut dst).unwrap();
    dst.truncate(n.try_into().ok()?);
    Some(std::ffi::OsString::from_vec(dst).into())''')
    s=body(s,'fn strip_query_and_fragment(','''    &spec[..k::ts_strip(spec.as_bytes()).unwrap() as usize]''')
    s=body(s,'fn split_package_specifier(','''    let n=k::ts_split(spec.as_bytes()).unwrap() as usize;
    (&spec[..n],if n==0 && spec.starts_with('@'){None}else{spec.get(n+1..).filter(|s|!s.is_empty())})''')
    s=body(s,'fn types_package_name(','''    let mut dst=vec![0;2*pkg_name.len()];
    let n=k::ts_types(pkg_name.as_bytes(),&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()''')
    s=s[:s.index('                if spec.is_empty()')]+'''                match k::ts_spec(spec.as_bytes()).unwrap() {
                    0=>continue,
                    1=>*self.locals.entry(spec.clone()).or_default() |= refs.runtime_locals.contains(&spec),
                    2=>self.resolve_relative(dir,&spec)?,
                    3=>self.resolve_package_import(dir,&spec)?,
                    4=>self.resolve_bare_specifier(dir,&spec,false)?,
                    _=>unreachable!(),
                }
'''+s[s.index('            }\n        }\n        Ok(())',s.index('                if spec.is_empty()')):]
    s=s.replace('if relative\n        .components()\n        .all(|part| matches!(part, Component::Normal(_)))','if k::ts_normal(path.as_bytes(),false).unwrap()')
    p.write_text('use ts_k_ffi::policy::ffi as k;\n'+s)
    p=src/'main.rs'
    s=p.read_text()
    p.write_text(s[:s.index('fn encode_hex(')]+(here/'cli.rs').read_text())
    (src/'driver.rs').write_bytes((here/'driver.rs').read_bytes())
    p=src/'lib.rs'
    s=p.read_text().replace('mod define;', 'mod define;\nmod driver;')
    s=s[:s.index('            .arg(format!("./')]+'''            .args(driver::argv(2,req.entry_file,&define_args(req.mode,public_env)))
'''+s[s.index('            .env_remove("NODE_PATH")'):]
    p.write_text(s.replace('.arg("--version")','.args(driver::argv(4,"",&[]))'))
    p=src/'check.rs'
    s=p.read_text().replace('use std::fmt::Write as _;','')
    s=s[:s.index('const HARNESS')]+s[s.index('pub fn types('):]
    s=s[:s.index('    let stem =')]+'''    let (harness,config,first)=crate::driver::files(req.entry_file,req.expected_sources,work.allow_ts_extensions);
'''+s[s.index('    let small ='):]
    s=s[:s.index('        .args([')]+'''        .args(crate::driver::argv(1,"",&[]))
'''+s[s.index('        .current_dir(stage)'):]
    p.write_text(s.replace('config.to_string()', 'config'))
    (src/'build_cursor.rs').write_bytes((here/'build.rs').read_bytes())
    p=src/'lib.rs'
    s=p.read_text().replace('mod driver;', 'mod driver;\nmod build_cursor;')
    s=body(s,'fn build_snapshot(', '    build_cursor::run(tools,req,public_env,output,roots)')
    p.write_text(s.replace('    mut roots: Option<snapshot::PackageRoots>', '    roots: Option<snapshot::PackageRoots>'))
    p=src/'snapshot.rs'
    s=p.read_text()
    p.write_text(s[:s.index('const SOURCE_EXTENSIONS')]+(here/'candidates.rs').read_text()+s[s.index('fn collect_exports_targets'):])
    p=src/'admit.rs'
    s=p.read_text()
    s=s.replace('if it.name == "Intl" {','if ts_k_ffi::policy::ffi::ts_intl_ref(it.name.as_bytes(),true,false).unwrap() {')
    import re
    s,count=re.subn(r'if is_intl_member_method\(prop\).*?id.name == "globalThis"\s*\)\)', '''if ts_k_ffi::policy::ffi::ts_intl_ref(prop.as_bytes(),false,
                 matches!(it.object.get_inner_expression(),Expression::Identifier(id) if id.name=="globalThis")).unwrap()''',s,flags=re.S)
    assert count==2
    s=s[:s.index('        let clause = bundle[')]+'''        let raw=bundle[export.range.clone()].as_bytes();
        let mut buf=vec![0;raw.len()];
        let n=ts_k_ffi::policy::ffi::ts_export(raw,&mut buf).unwrap();
        let clause=std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
'''+s[s.index('        let start = export.range.start'):]
    p.write_text(s)
    p=src/'check.rs'
    s=p.read_text()
    s=s[:s.index('        let Some((site, message))')]+'''        let mut pos=[0;3];
        let start=ts_k_ffi::policy::ffi::ts_site(row.as_bytes(),&mut pos).unwrap();
        if start==0 {
            messages.push(row.to_owned());
            continue;
        }
        let (file,line,col,message)=(&row[..pos[0] as usize],pos[1],pos[2],&row[start as usize..]);
'''+s[s.index('        let Some(resolved) = checker_input'):]
    p.write_text(s)
    s=body(s,'fn checker_input(','''    use ts_k_ffi::policy::ffi as k;
    if !k::ts_probe(line.as_bytes()).unwrap() {return None}
    let resolved=stage.join(line).canonicalize().ok()?;
    let file=resolved.file_name().map_or(&[][..],|f|f.as_encoded_bytes());
    let library=checker_dir.is_some_and(|dir|resolved.parent()==Some(dir));
    let permitted=k::ts_permit(file,resolved.starts_with(stage),library).unwrap();
    (permitted && resolved.is_file()).then_some(resolved)''')
    p.write_text(s.replace('use std::path::{Component, Path, PathBuf};','use std::path::{Path, PathBuf};'))
    p=src/'admit.rs'
    s=p.read_text()
    s=s.replace('if export.as_ref().map(|clause| &clause.range) != range.as_ref() {','''let matches_range=|a:Option<&Range<usize>>,b:Option<&Range<usize>>| {
            let endpoints=|r:&Range<usize>|(r.start as u64,r.end as u64);
            let (x,y)=a.map_or((0,0),endpoints);
            let (u,v)=b.map_or((0,0),endpoints);
            ts_k_ffi::policy::ffi::ts_range(a.is_some(),x,y,b.is_some(),u,v).unwrap()
        };
        if !matches_range(export.as_ref().map(|clause| &clause.range), range.as_ref()) {''')
    p.write_text(s.replace('parsed.range == (0..slice.len())','matches_range(Some(&parsed.range),Some(&(0..slice.len())))'))
    (src/'manifest.rs').write_bytes((here/'manifest.rs').read_bytes())
    p=src/'lib.rs'
    s=p.read_text().replace('mod driver;', 'mod driver;\nmod manifest;')
    s=s.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeMap;')
    s=s[:s.index('    let mut expected: BTreeSet')]+'''    if let Some(message)=manifest::difference(req.expected_sources,&out.exports,local) {
        return Err(BuildError::new("contract-ts-exports",message));
    }
'''+s[s.index('    let raw = fs::read_to_string(stage.join(BUNDLE_FILENAME))'):]
    s=s.replace('if exports.iter().collect::<BTreeSet<_>>() != actual {','if manifest::difference(&exports,&out.exports,false).is_some() {')
    s=s[:s.index('    let json = serde_json::to_string_pretty')]+'''    let manifest_json=manifest::publish(&manifest);
'''+s[s.index('    Ok(BuiltBundle {'):]
    p.write_text(s.replace('manifest_json: format!("{json}\\n"),','manifest_json,'))

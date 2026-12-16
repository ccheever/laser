"""Adapt the pinned library and part resolver in the scratch Cargo tree."""
from pathlib import Path
import shutil

def install_archive(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_archive.rs')
    shutil.copyfile(Path(__file__).with_name('participants.rs'),src/'xtc_participants.rs')
    shutil.copyfile(Path(__file__).with_name('unpack.rs'),src/'xtc_unpack.rs')
    lib=src/'lib.rs'
    code=lib.read_text()
    for name,body in {
        'validate_windows_files':'crate::xtc_archive::windows(m)',
        'validate_manifest_structure':'crate::xtc_archive::validate(m,None)',
        'validate_manifest':'crate::xtc_archive::validate(m,Some(target))',
        'pin_from':'crate::xtc_archive::pin(manifest)',
        'unpack':'crate::xtc_unpack::run(bytes,expected,target)',
        'digest':'crate::xtc_archive::digest(bytes)',
        'hex':'crate::xtc::xtc_archive_hex(s.as_bytes(),n as u64).unwrap()',
        'safe':'crate::xtc::xtc_archive_safe(name.as_bytes()).unwrap()',
        'archive_executable':'''use std::os::unix::{ffi::OsStrExt,fs::PermissionsExt};
    let leaf=path.file_name().unwrap_or_default().as_bytes();
    crate::xtc::xtc_archive_executable(leaf,target.as_bytes(),metadata.permissions().mode(),true).unwrap()''',
        'component_entry':'crate::xtc_archive::entry(component,target)',
        'compress_archive':'crate::xtc_archive::compress(raw,limit,gzip)',
    }.items():
        code=replace(code,name,'    '+body)
    code=code.replace('fn append(tar: &mut tar::Builder<Vec<u8>>,','fn append(tar: &mut Vec<u8>,')
    code=replace(code,'append','    crate::xtc_archive::append_record(tar,name,bytes,exec,false)')
    code=code.replace('let mut tar = tar::Builder::new(Vec::new());','let mut tar = Vec::new();')
    code=code.replace('let raw = tar.into_inner().map_err(io)?;',
        'crate::xtc_archive::append_record(&mut tar,"",&[],false,true)?;\n    let raw = tar;')
    assert code.count("serde_json::to_vec(&manifest).map_err(io)?")==1
    code=code.replace("serde_json::to_vec(&manifest).map_err(io)?","crate::xtc_archive::encode(&manifest)?")
    assert 'tar::Builder' not in code and 'tar.into_inner' not in code
    lib.write_text(code+'\nmod xtc_archive;\nmod xtc_participants;\nmod xtc_unpack;\n')
    parts=src/'parts.rs'
    code=replace(parts.read_text(),'parts_for','    crate::xtc_archive::parts(usage)')
    code=replace(code,'part_directories','''    core.parts.iter().filter_map(|(name,p)| {
        let directory=f.cache.join(&p.sha256);
        let publish=crate::xtc_archive::show(name,|op| match op {
            1=>std::fs::symlink_metadata(&directory).is_err_and(|e|e.kind()==NotFound),
            2=>directory.join(".complete.json").is_file(),
            _=>unreachable!(),
        });
        publish.then(||(name.clone(),directory))
    }).collect()''')
    code=replace(code,'install_parts','    crate::xtc_participants::run(f,core,usage,requested,app)')
    parts.write_text(code)
    lib.write_text(lib.read_text()+'\npub use xtc_archive::bootstrap as xtc_bootstrap_args;\n')
    main=src/'main.rs'
    main.write_text(bootstrap(main.read_text()))

    # The archive test launches the pinned Python suite as a child.
    # Replace only the retention body in its scratch implementation.
    here=Path(__file__).parent
    shutil.copyfile(here/'retention.rs',src/'xtc_retention.rs')
    pack=base/'pack.py'
    text=pack.read_text()
    start=text.index('def retain(origin, keep):')
    end=text.index('def parse_cli(argv):',start)
    body=(here/'retention_driver.py').read_text()
    pack.write_text(text[:start]+body[body.index('def retain('):]+'\n'+text[end:])

def bootstrap(code):
    # Preserve the original command bodies and side effects. Replace the
    # selectors, flags, argument indices and deferred update refusal.
    def cut(start,end,body):
        nonlocal code
        a=code.index(start)
        b=code.index(end,a)
        code=code[:a]+body+code[b:]
    cut('    let args:', '        println!("{TARGET}");','''    let (op,plan,args,later)=xtc_bootstrap_args(
        std::env::args_os().skip(1).collect(),TARGET,cfg!(windows),std::env::consts::OS,std::env::consts::ARCH)?;
    if op==1 {
''')
    cut('    if args.first()', '        let component:', '    if op==2 {\n')
    cut('    if args.first()', '        let component:', '''    if op==3 {
        let verified=plan[1]&2!=0;
        let base=plan[2] as usize;
''')
    cut('    if args.first()', '        let verified =', '''    if op==4 {
        let (airgapped,as_json,all_pages)=(plan[1]&1!=0,plan[1]&4!=0,plan[1]&8!=0);
        let (origin,anchor)=(&args[plan[2] as usize],&args[plan[3] as usize]);
''')
    cut('    #[cfg(windows)]','            let app = Path::new(app);','''    #[cfg(unix)]
    if op==5 {
            let (app,root)=(&args[1],&args[2]);
''')
    cut('        }\n    }\n    let usage =', '    let location =','''    }
    let split=plan[2] as usize;
    let (airgapped,verify_requested)=(plan[1]&1!=0,plan[1]&2!=0);
''')
    cut('    if args[split + 1] == "update"', '        println!("{}", update.text());','''    if op==10 {return Err(Refusal::new("toolchain.usage",later))}
    if matches!(op,7..=9) {
        let cache=Path::new(&args[2]);
        let origin=Path::new(&origin);
        let check=op==8;
        let update=if op==9 {
            update_core_in_cache_with_airgap(spelt,origin,cache,airgapped)?
        } else {
            update_in_cache_with_airgap(spelt,origin,cache,check,airgapped)?
        };
''')
    return code

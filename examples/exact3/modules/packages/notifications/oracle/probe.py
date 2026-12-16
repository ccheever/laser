"""Build the adapter and the unmodified Rust library as sibling packages."""
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess


def generated(crate, work, rust, rel, name, oracle, cargo, run, info):
    stock=crate.with_name(crate.name+'-stock')
    stock.mkdir(exist_ok=True)
    manifest=crate/'Cargo.toml'
    saved=manifest.read_text()
    lock=work/'Cargo.lock'
    before=lock.read_text()
    newname=name+'-stock'
    (stock/'Cargo.toml').write_text(saved.replace('"'+name+'"','"'+newname+'"',1))
    shutil.copytree(rust/rel/'src',stock/'src',dirs_exist_ok=True)
    for folder in ('android','swift','web','declarations'):
        if (crate/folder).exists() and not (stock/folder).exists():
            (stock/folder).symlink_to(crate/folder)
    try:
        manifest.write_text(saved+f'\n[dev-dependencies.rust_ref]\npackage="{newname}"\npath="../{stock.name}"\n')
        run('cargo','tree','--offline',cwd=work)
        def packages(text):
            return set(re.findall(r'name = "(.*?)"\nversion = "(.*?)"(?:\nsource = "(.*?)"\nchecksum = "(.*?)")?',text))
        added=packages(lock.read_text())-packages(before)
        assert len(added)==1 and next(iter(added))[0]==newname,added
        fixture=(oracle/'compare.rs').read_bytes()
        (crate/'examples/compare.rs').write_bytes(fixture)
        output=cargo('run','--release','--quiet','-p',name,'--example','compare')
        data=json.loads(output)
        assert data and all(n>=1000000 for n in data.values()),data
        info['comparison']={'source_sha256':hashlib.sha256(fixture).hexdigest(),'counts':data}
        print('Rust vs adapter',data,flush=True)
    finally:
        manifest.write_text(saved)
        lock.write_text(before)


def bypass(crate, work, name, files, cargo, info):
    # The normal build and the test sources never contain this fault.
    binding=crate/'src/k.rs'
    original=binding.read_text()
    names=sorted(set(re.findall(r'\bk::((?:oa|db|nt|rc)_\w+)\(', '\n'.join(p.read_text() for p in files))))
    from harvest import platform_replay
    names.append("base_find")
    assert names
    modified=original
    for entry in names:
        pat=r'(pub fn '+entry+r'\([^\n]+\{)'
        def inject(match):
            return match[0]+f'''
    if std::env::var("MODULE_SKIP_K").as_deref()==Ok("{entry}") {{
        eprintln!("skipped entry {entry}");
        return Ok(Default::default());
    }}'''
        modified,n=re.subn(pat,inject,modified)
        assert n==1,entry
    try:
        binding.write_text(modified)
        extra=Path('oracle/boundary.rs')
        if extra.exists():
            with (crate/'src/lib.rs').open('a') as f:
                f.write('\n#[cfg(test)] mod adapter_boundary {\n'+extra.read_text()+'\n}\n')
        cases=platform_replay(crate)
        messages=cargo('test','--no-run','--message-format=json','--lib','-p',name)
        exe=next(o['executable'] for o in map(json.loads,messages.splitlines()) if o.get('executable'))
        def trial(entry):
            p=subprocess.run([exe,'--test-threads=1'],cwd=crate,env=dict(os.environ,MODULE_SKIP_K=entry),
                             capture_output=True,text=True,timeout=60)
            return p.returncode,p.stdout+p.stderr
        status,log=trial('')
        assert status==0,log[-1300:]
        info["platform_replay"]=[case for case in cases if f"test platform_replay::{case} ... ok" in log]
        assert info["platform_replay"]==cases
        missed=[]
        failed={}
        for entry in names:
            status,log=trial(entry)
            if status==0 or 'skipped entry '+entry not in log:
                missed.append(entry)
            else:
                failed[entry]=re.findall(r'test (\S+) \.\.\. FAILED',log)
        print('ABI bypass',len(failed),'refused. Survivors',missed,flush=True)
        assert not missed,missed
        assert set(failed["base_find"]) >= {"platform_replay::"+case for case in cases}
        info['bypass']={'fault':'return Ok(Default::default()) before calling K','failed_tests':failed}
    finally:
        binding.write_text(original)

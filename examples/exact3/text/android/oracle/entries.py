"""Observe the generated K bindings beneath each public adapter entry."""
from pathlib import Path
import hashlib, json, os, re, subprocess
import integrate, source

def public_entries():
    names=[]
    for path in ['lib.rs','jni.rs']:
        owner=trait=None
        for line in Path('oracle/adapter',path).read_text().splitlines():
            if line.startswith('impl'):
                trait=' for ' in line
                owner=line.split(' for ')[-1] if trait else re.sub(r'^impl(?:<[^>]+>)? ','',line)
                owner=owner.split('<')[0].split()[0]
            if line=='}': owner=trait=None
            found=re.match(r'^ *(pub )?(?:unsafe )?fn (\w+)\(',line)
            if found and (found[1] or trait):
                names.append((owner+'.' if owner else '')+found[2])
    assert len(set(names))==len(names)
    return sorted(names)

def instrument(out,src):
    # Count only calls that returned from the generated foreign binding.
    # The production binding, adapter and archive remain unchanged.
    for name in ['owned','android','jni_owner']:
        code=(out/(name+'.rs')).read_text()
        if name=='android':
            assert code.count('LaserError::from_status(st)?;')==2
            code=code.replace('LaserError::from_status(st)?;','LaserError::from_status(st)?; crate::tick();')
        else:
            assert 'status((pair >> 32) as u32)?;' in code
            code=code.replace('status((pair >> 32) as u32)?;','status((pair >> 32) as u32)?; crate::tick();')
            needle='status(unsafe { create(self.state.as_ptr(), index) })'
            assert code.count(needle)==1
            code=code.replace(needle,needle+'.inspect(|_| crate::tick())')
        (src/(name+'.rs')).write_text(code)
    with (src/'lib.rs').open('a') as f:
        f.write("""
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static CALLS: AtomicUsize = AtomicUsize::new(0);
fn tick() { CALLS.fetch_add(1, Relaxed); }
pub fn calls() -> usize { CALLS.load(Relaxed) }
pub fn checked_len(n:usize) -> u32 { length(n) }
""")

def hashes():
    actual={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(Path('oracle/adapter').glob('*.rs'))}
    assert actual==json.loads(Path('oracle/adapter-hashes.json').read_text()),'adapter source differs from reviewed files'
    return actual

def challenge(src,out,run,flags,client,exe):
    # Link a second copy of the actual K owner with one valid mark removed.
    # Both requests still complete. The unmodified adapter must expose the
    # change, while an adapter that independently sorts the input cannot.
    assert run(exe,'boundaries').strip()=='[0, 1, 2]'
    alt=src/'changed'
    alt.mkdir(exist_ok=True)
    needle='if marks[i]!=0 and not reply.push(i)'
    code=source.owner()
    assert code.count(needle)==1
    path=alt/'owned.lsrk'
    path.write_text(code.replace(needle,'if i!=1 and marks[i]!=0 and not reply.push(i)'))
    run(os.environ['LASER'],'build',path,'--owner','TaSession','--release','--lean','--emit-abi',alt,'--static-lib',alt/'libowned.a')
    import shutil
    for name in ['android.rs','jni_owner.rs','jni.rs','lib.rs','boundary.rs']:
        shutil.copyfile(src/name,alt/name)
    binding=alt/'owned.rs'
    binding.write_text(binding.read_text().replace('status((pair >> 32) as u32)?;', 'status((pair >> 32) as u32)?; crate::tick();'))
    def answer():
        lib=alt/'libta_adapter.rlib'
        run(*flags,'--crate-type=rlib','--crate-name=ta_adapter',alt/'lib.rs','-Awarnings',
            '-Lnative='+str(alt),'-Lnative='+str(out),'-lstatic=android','-lstatic=owned','-lstatic=jni_owner','-o',lib,
            env=dict(os.environ,TA_ABI=str(alt)))
        run(*flags,'--extern=ta_adapter='+str(lib),client,'-Awarnings','-o',alt/'probe')
        return run(alt/'probe','boundaries').strip()
    changed=answer()
    assert changed=='[0, 2]',('adapter did not return altered K boundaries',changed)
    path=alt/'lib.rs'
    code=path.read_text()
    before='let mut v = vec![17,'
    result='boundaries: r[end..].iter().map(|&i| i as usize).collect(),'
    assert code.count(before)==code.count(result)==1
    path.write_text(code.replace(before,"""let mut stock = ans.clone().unwrap_or_default();
        stock.retain(|&i| text.is_char_boundary(i));
        stock.sort_unstable();
        stock.dedup();
        """+before).replace(result,'boundaries: stock,'))
    bypass=answer()
    assert bypass=='[0, 1, 2]' and bypass!=changed
    return dict(changed=changed,independent_rust_answer_refused=bypass)

def compare(tree,out,run,flags):
    src=out/'entries'
    src.mkdir(exist_ok=True)
    integrate.adapter(tree,src)
    instrument(out,src)
    lib=src/'libta_adapter.rlib'
    run(*flags,'--crate-type=rlib','--crate-name=ta_adapter',src/'lib.rs','-Awarnings',
        '-Lnative='+str(out),'-lstatic=android','-lstatic=owned','-lstatic=jni_owner','-o',lib,
        env=dict(os.environ,TA_ABI=str(src)))
    client=src/'client.rs'
    client.write_text('#![allow(unsafe_op_in_unsafe_fn)]\n#[path='+json.dumps(str(tree/'text/android/src/jni.rs'))+'] mod original;\n'+
                      Path('oracle/jni.rs').read_text().split('#[derive(Debug)]\nstruct Case')[0]+Path('oracle/entries.rs').read_text())
    exe=src/'probe'
    run(*flags,'--extern=ta_adapter='+str(lib),client,'-Awarnings','-o',exe)
    def observe(which):
        r=subprocess.run([exe,which],cwd=out,capture_output=True,text=True)
        if r.returncode: print(r.stderr[-1800:]); r.check_returncode()
        calls=re.findall(r'^entry (\S+) (\d+)$',r.stderr,re.M)
        assert sorted(n for n,_ in calls)==public_entries(),(calls,public_entries())
        assert r.stdout.count('recovered ')==4
        return r.stdout,{name:int(n) for name,n in calls}
    stock,original=observe('stock')
    result,observed=observe('adapter')
    assert result==stock,(result[:800],stock[:800])
    assert all(n==0 for n in original.values())
    assert all(observed.values())
    refused=[]
    for entry in public_entries():
        # Exercise the real Rust producer, including stateful constructors
        # and destructors. An earlier successful K call earns no credit.
        r=subprocess.run([exe,entry],cwd=out,capture_output=True,text=True)
        assert r.stdout==result+stock,entry
        assert r.returncode==42 and re.findall(r'^no K binding returned for (.+)$',r.stderr,re.M)==[entry],entry
        refused.append(entry)
    perturbation=challenge(src,out,run,flags,client,exe)
    hashes()
    return dict(boundary_challenge=perturbation,entries=len(observed),binding_calls=observed,stock_substitutions_refused=len(refused),
                host_unwinds=stock.count('recovered '),transcript=hashlib.sha256(stock.encode()).hexdigest())

def coverage(tree):
    import csv
    rows=[]
    with Path('coverage.csv').open() as f:
        for row in csv.DictReader(f):
            name=row['rust_path']
            n=(tree/name).read_bytes().count(b'\n')
            assert n==int(row['rust_lines']),name
            assert all(Path(p).is_file() for p in row['k_paths'].split())
            if row['kind']=='test': assert row['status']=='replayed'
            rows.append(dict(path=name,lines=n,status=row['status'],rung=int(row['rung'])))
    files=sorted(str(p.relative_to(tree)) for p in (tree/'text/android').rglob('*.rs'))
    assert files==sorted(r['path'] for r in rows)
    return rows

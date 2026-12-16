"""Rebuild the native sessions and verify one sample per changed owner."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
from owners import owners,build,parts,folder
from run import compiler_pin,run,scratch,laser

root=folder.parent
def digest(data):
    return hashlib.sha256(data).hexdigest()

def check(name,sample):
    unit='prep_'+name
    owner,src,prefix=parts(name)
    result=build(name)
    work=scratch/(unit+'_test')
    work.mkdir(exist_ok=True)
    mutant=work/'sample'
    mutant.mkdir(exist_ok=True)
    (mutant/'before').write_text(prefix)
    shutil.copyfile(src,mutant/src.name)
    driver=(folder/'owner_driver.rs').read_bytes()+(folder/(name+'_test.rs')).read_bytes()
    (work/'fixed.rs').write_bytes(driver)
    binding=(scratch/unit/(unit+'.rs')).read_bytes()
    (work/'binding.rs').write_bytes(binding)
    vectors={}
    for path in (folder/'vectors').glob('*.bin'):
        if path.name.encode() in driver:
            shutil.copyfile(path,work/path.name)
            vectors[path.name]=digest(path.read_bytes())
    assert vectors
    (mutant/'main.c').write_text('extern void test_prepare(int); int main(int n,char** v){test_prepare(n-1);return 0;}\n')
    run('rustc','--edition=2021','--crate-type=staticlib','-O','fixed.rs','-o','fixed.a',cwd=work)
    libs='-liconv -framework Security -framework CoreFoundation' if platform.system()=='Darwin' else '-ldl -lpthread -lm'
    run('clang','sample/main.c','fixed.a','../lib'+unit+'.a',*libs.split(),'-o','trial',cwd=work)
    run('./trial','extended',cwd=work)
    # Native owner host symbols include a hash of the implementation.
    # Require identical binding signatures before renaming that hash in C.
    (mutant/'stable.rs').write_bytes(binding)
    (mutant/'normalize.py').write_text(r"""
from pathlib import Path
import re
current,=Path('abi').glob('*.rs')
pattern=r'laser_host__ko\d+_\w+?_[a-f0-9]{16}_'
stable=Path('stable.rs').read_text()
old,=set(re.findall(pattern,stable))
new,=set(re.findall(pattern,current.read_text()))
assert current.read_text().replace(new,old)==stable
body=current.with_suffix('.c').read_text()
assert new in body
Path('abi/stable.c').write_text(body.replace(new,old))
""")
    fast=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
          f"""sed '/^from "/s/.*//' before {src.name} > {unit}.lsrk && """
          f'"$LASER" build {unit}.lsrk --release --lean --owner {owner} --emit-abi abi --static-lib mutant.a && '
          'python3 normalize.py && '
          f'clang -O3 -ffp-contract=off main.c "$PREP_FIXED" abi/stable.c {libs} -o trial && ./trial')
    if name!='index':
        fast=fast.replace(' --static-lib mutant.a','')
    full=fast+' extended'
    report=root/('sample-'+name+'.tsv')
    receipt=root/('sample-'+name+'.json')
    evidence=dict(pin=compiler_pin(),rustc=run('rustc','--version').strip(),target=platform.machine(),
                  owner=digest(src.read_bytes()),shared=digest(prefix.encode()),driver=digest(driver),
                  binding=digest(binding),vectors=vectors,script=digest(Path(__file__).read_bytes()),
                  fast=fast,full=full)
    assert 'git='+compiler_pin() in run(laser,'--version')
    if sample:
        # Check a semantically neutral change in a separately generated unit.
        edited=mutant/src.name
        edited.write_text(src.read_text().replace('return false','return 1==2',1))
        env=dict(os.environ,PREP_FIXED=str(work/'fixed.a'))
        subprocess.run(fast,shell=True,cwd=mutant,env=env,check=True)
        edited.write_bytes(src.read_bytes())
        for entry in [mutant/'trial',mutant/'mutant.a',mutant/(unit+'.lsrk')]:
            entry.unlink(missing_ok=True)
        shutil.rmtree(mutant/'abi')
        out=work/'sample.tsv'
        status=subprocess.run(['kmutate',src.name,'--root','.','--seed','1','--max','40','--jobs','2',
                               '--timeout','300','--fast',fast,'--run',full,'--out',out],
                              cwd=mutant,env=dict(os.environ,PREP_FIXED=str(work/'fixed.a')))
        assert status.returncode in (0,1)
        shutil.copyfile(out,report)
    evidence['sample']=digest(report.read_bytes())
    if sample:
        receipt.write_text(json.dumps(evidence,indent=2)+'\n')
    saved=json.loads(receipt.read_text())
    if name=='index' and saved.get('script')!=evidence['script']:
        # The original sample timed out on an inclusive binary search.
        # Retain the original receipt, including all driver and command hashes.
        retry=json.loads((root/'tail-retry.json').read_text())
        assert retry['sample_script']==saved['script'] and retry['validator']==evidence['script']
        assert retry['case']==digest((folder/'tail_test.rs').read_bytes())
        assert retry['receipt']==digest(receipt.read_bytes())
        assert {**saved,'script':evidence['script']}==evidence
    else:
        assert saved==evidence,name
    rows=list(csv.DictReader(report.open(),delimiter='\t'))
    assert 0<len(rows)<=40
    reasons={(r['file'],r['line']) for r in csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t') if r['reason']}
    for r in rows:
        if r['result']=='timeout':
            assert (name,r['line'],r['was'],r['became'])==('index','101','<','<=')
            lines=src.read_text().splitlines(keepends=True)
            assert lines[100].strip()=='while lo<hi:'
            lines[100]=lines[100].replace('<','<=')
            (work/'tail.rs').write_bytes((folder/'owner_driver.rs').read_bytes()+(folder/'tail_test.rs').read_bytes())
            run('rustc','--edition=2021','-O','--crate-type=staticlib','tail.rs','-o','tail.a',cwd=work)
            run('clang','sample/main.c','tail.a','../lib'+unit+'.a',*libs.split(),'-o','control',cwd=work)
            run('./control',cwd=work)
            (mutant/src.name).write_text(''.join(lines))
            # Require successful compilation and link before testing the fault.
            env=dict(os.environ,PREP_FIXED=str(work/'tail.a'))
            subprocess.run(fast.rsplit(' && ./trial',1)[0],shell=True,cwd=mutant,env=env,check=True)
            probe=subprocess.run(['./trial'],cwd=mutant,capture_output=True,timeout=300)
            assert probe.returncode and b'panicked at tail.rs:' in probe.stderr and b'Err` value: Trap' in probe.stderr,probe.stderr[:300]
            result['retry']='inclusive cluster bound trapped on missing tail'
            continue
        assert r['result']=='refused' or (r['result']=='SURVIVED' and (src.name,r['line']) in reasons),r
    result.update(tried=len(rows),survivors=sum(r['result']=='SURVIVED' for r in rows),proof=digest(receipt.read_bytes()))
    return result

if __name__=='__main__':
    if sys.argv[1:]:
        print(check(sys.argv[1],'--sample' in sys.argv))
    else:
        path=root/'evidence.json'
        data=json.loads(path.read_text())
        assert data['ok']
        (scratch/"pre-owner.json").write_text(json.dumps(data))
        path.write_text('{"ok":false,"reason":"owner checks pending"}\n')
        data['owners']={n:check(n,False) for n in owners}
        path.write_text(json.dumps(data,indent=2)+'\n')

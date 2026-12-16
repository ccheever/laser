"""A separate native owner graph. Use the lead's sources unchanged."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys

here = Path(__file__).resolve().parent.parent
env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve().parent/'byte_work'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR']=str(work)
commands = []


def invoke(*args, fail=False):
    commands.append(' '.join(map(str,args)).replace(str(work),'$WORK').replace(str(here),'.')
                    .replace(str(here.parent),'..').replace(laser,'$LASER'))
    proc = subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if (proc.returncode != 0) != fail:
        raise RuntimeError(commands[-1]+'\n'+proc.stdout[:1800])
    return proc.stdout


def harvest():
    rust = Path(env['RUST_TREE']) if 'RUST_TREE' in env else Path(env['LANE_ROOT'])/'rust'
    fixture = (rust/'game/store/tests/fallback_contract.rs').read_text()
    include = work/'fixture.rs'
    include.write_text(fixture[fixture.index('use exact_game_data'):])
    env['STORE_FALLBACK_CONTRACT'] = str(include)
    manifest = (here.parent/'oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    manifest = manifest.replace('../../../../../../rust',str(rust.resolve()))
    (work/'Cargo.toml').write_text(manifest+'[[bin]]\nname="byte-vectors"\npath="bytes.rs"\n')
    shutil.copyfile(here.parent/'oracle/Cargo.lock',work/'Cargo.lock')
    shutil.copyfile(here/'oracle/bytes.rs',work/'bytes.rs')
    return invoke('cargo','run','--quiet','--locked','--offline','--manifest-path',work/'Cargo.toml',
                  '--target-dir',work/'target','--bin','byte-vectors')


def join():
    src = (here.parent/'types.lsrk').read_text()
    for provider in ['loan','slot']:
        src += '\n'+(here.parent/'shared'/(provider+'.lsrk')).read_text().replace('pub fn ','fn ').replace('pub record ','record ')
    head, owner=(here/'bytes_owner.lsrk').read_text().split('owner GsByteColumn:')
    return src+'\n'+head, 'owner GsByteColumn:'+owner


def suite(source, raw):
    chunks = raw.split('\n9,')
    assert len(chunks)==2
    chunks[1]='0,'+chunks[1]
    code = source+'\n'+(here/'access.lsrk').read_text()+'\n'+(here/'oracle/bytes_test.lsrk').read_text()
    for i, chunk in enumerate(chunks):
        payload = b''.join(struct.pack('<8I',*map(int,line.split(','))) for line in chunk.splitlines())
        packed = ''.join('\\x%02x'%b for b in payload)
        code += f'\n@export_abi\npub fn test_gs_bytes_{i}() -> bool:\n\treturn gs_bytes_compare(b"{packed}")\n'
    return code


def check():
    mode = sys.argv[1:]
    saved = here/'oracle/bytes.csv'
    if mode==['vectors']:
        saved.write_text(harvest())
        return
    if not mode:
        assert harvest()==saved.read_text(), 'byte observations differ from stock Rust'
    source,owner=join()
    raw=saved.read_text()
    env.update(BYTE_CASES=str(saved),BYTE_BINDINGS=str(work/'abi/byte_column.rs'))
    unit=work/'byte_column.lsrk'
    unit.write_text(source+owner)
    portable=work/'byte_cases.lsrk'
    portable.write_text(suite(source,raw))
    if mode==['prepare']: return
    abi=json.loads(invoke(laser,'build',unit,'--owner','GsByteColumn','--release','--lean',
                          '--emit-abi',work/'abi','--static-lib',work/'libcolumn.a','--json'))
    assert abi['verification_mode']=='lean4'
    invoke('rustc','--edition=2021',here/'oracle/byte_session.rs','-L',work,'-lstatic=column','-o',work/'session')
    invoke(work/'session')
    if mode==['native']: return
    def replay(path, fail=False):
        result=json.loads(invoke(laser,'test',path,'--pilot-fuel','30000000','--json',fail=fail))
        assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
        assert result['ok']!=fail and not result['fuel_exhausted']
        assert result['failed']>0 if fail else result['passed']==3
        return result
    verdict=replay(portable)
    if mode==['mutant']: return
    wasm=work/'bytes.wasm'
    build=json.loads(invoke(laser,'build',portable,'--target=wasm32','--release','--lean','-o',wasm,'--json'))
    count=int(invoke('node',here.parent/'oracle/wasm.js',wasm))
    assert count==verdict['passed']
    rejected=[]
    for line in (here/'oracle/byte_mutations.tsv').read_text().splitlines():
        label,old,new=line.split('\t')
        code=portable.read_text()
        assert code.count(old)==1, old
        mutant=work/(label+'.lsrk')
        mutant.write_text(code.replace(old,new))
        replay(mutant,True)
        rejected.append(label)
    proof=abi['lean_ir']
    info=dict(commands=commands, compiler=invoke(laser,'--version').strip(),rustc=invoke('rustc','--version').strip(),
              rust_pin=env['EXACT3_PIN'],owner_sha256=hashlib.sha256(unit.read_bytes()).hexdigest(),
              vectors_sha256=hashlib.sha256(saved.read_bytes()).hexdigest(), vectors=len(raw.splitlines()),
              tests=count, wasm=count, arms=verdict['arms'], rejected=rejected,
              session='passed', native=dict(approved=proof['approved'],residual=proof['total']-proof['approved']))
    (here/'byte-evidence.json').write_text(json.dumps(info,indent=2)+'\n')
    print(info['vectors'],count,'byte column tests on native, Pilot and Wasm',len(rejected),'mutations rejected')


if __name__=='__main__':
    check()

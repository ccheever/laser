import shutil, hashlib, csv, ast, lzma, json, os, platform, re, struct, subprocess, sys
from pathlib import Path
from collections import Counter

root=Path.cwd()
out=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'layout-lengths'
out.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(out)
rust=Path(os.environ.get('RUST_TREE','.')).resolve()
laser=os.environ['LASER']
def compiler():
    pin=os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
    if not pin or not re.fullmatch('[0-9a-f]{40}',pin):
        raise ValueError('set K_PIN or LASER_PIN to the compiler commit')
    return pin

def binary_hash():
    return hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()

e={'host':platform.platform(),'passed':False,'commands':[]}

def run(*args,cwd=root,env=None):
    cmd=list(map(str,args))
    s=' '.join(cmd).replace(laser,'laser').replace(str(out),'$OUT').replace(str(root),'$GROUP').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    e['commands'].append(s)
    p=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE)
    if p.returncode:
        print(s,p.stdout.decode(errors='replace')[-2000:])
        p.check_returncode()
    return p.stdout

def join():
    core=ast.literal_eval(next(line.split('=',1)[1].strip() for line in Path('../oracle/run.py').read_text().splitlines() if line.startswith('SOURCES =')))
    files=[*['../'+f for f in core],*Path('SOURCES').read_text().split(),'oracle/values.lsrk','oracle/probe.lsrk']
    return '\n'.join(Path(x).read_text() for x in files)

def generator(name,work=rust,env=None,flags=(),link=()):
    data=run('cargo','build','--offline','--locked','--release','-p','exact-layout','--message-format=json',*flags,cwd=work,env=env)
    libs=[Path(f) for a in map(json.loads,data.splitlines()) if a['reason']=='compiler-artifact' for f in a['filenames'] if f.endswith('.rlib')]
    lib=next(Path(f) for a in map(json.loads,data.splitlines()) if a['reason']=='compiler-artifact' and a['target']['name']=='exact_layout' for f in a['filenames'] if f.endswith('.rlib'))
    if name=='core':
        math=next(l for l in libs if l.name.startswith('liblibm-'))
        link=('--extern',f'libm={math}')
    run('rustc','--edition=2024','-Copt-level=3','-Cpanic=abort','-Clto=thin','--extern',f'exact_layout={lib}',*[f'-Ldependency={l.parent}' for l in libs],*link,root/f'oracle/{name}.rs','-o',out/name,cwd=rust)
    return out/name

def parser_sweep():
    lib=out/'libparser_k.rlib'
    run('rustc','--edition=2024','--crate-name=lengths_k','--crate-type=rlib','-Copt-level=3',
        out/'lengths.rs',f'-Lnative={out}','-lstatic=lengths','-o',lib,cwd=rust)
    exe=generator('parser',link=['--extern',f'lengths_k={lib}'])
    counts=json.loads(run(exe))
    print('AuthoredPercentage::from_str',counts,flush=True)
    assert counts['compared']>=1_000_000 and counts['mismatches']==0
    assert counts['compared']==sum(counts[k] for k in ('ok','number','precision','exponent'))
    return counts

def selection(core):
    # Only the result's px has platform-dependent bits. Preserve both
    # operand orders in the corpus and measure stock separately.
    rows=bytearray(run(out/'check','--selection'))
    words=struct.unpack('<4Q',run(core,'--selection'))
    pos=0
    e['selection']={}
    for i,expected in enumerate(words):
        n,m,tag,strict,op=struct.unpack_from('<5I',rows,pos)
        assert (n,m,tag,strict,op)==(26,10,11,1,514+i//2)
        offset=pos+8+4*(n+3)
        actual=struct.unpack_from('<Q',rows,offset)[0]
        assert actual in (0, 1<<63) and expected in (0, 1<<63)
        result=e['selection'].setdefault(['fmin','fmax'][i//2],
            dict(inputs=0,different=0,max_ulp=0,stock_bits=[],libm_bits=[]))
        result['inputs']+=1
        result['different']+=int(actual!=expected)
        result['stock_bits'].append(hex(actual))
        result['libm_bits'].append(hex(expected))
        struct.pack_into('<Q',rows,offset,expected)
        pos+=8+4*(n+m)
    assert pos==len(rows)
    (out/'selection.bin').write_bytes(rows)
    return bytes(rows)

def generate():
    generator('check')
    files=['src/style/tests.rs','src/calculation.rs','tests/style_forms.rs']
    inputs=set()
    for f in files:
        inputs.update(re.findall(r'"([+0-9eE.-]+)"', (rust/'layout/api'/f).read_text()))
    (out/'inputs').write_text('\n'.join(sorted(inputs))+'\n')
    public=run(out/'check',out/'inputs')
    (out/'stock.bin').write_bytes(public)
    core=generator('core',env={**os.environ,'RUSTFLAGS':'--cfg exact_core_no_std'},flags=('--target-dir',out/'target-core'))
    public+=run(core)+selection(core)
    unique=set()
    for b in [public,(out/'calls.bin').read_bytes()]:
        pos=0
        count=0
        while pos<len(b):
            n,m=struct.unpack_from('<II',b,pos)
            end=pos+8+4*(n+m)
            assert end<=len(b)
            unique.add(b[pos:end])
            pos=end
            count+=1
    e['captured_calls']=count
    return b''.join(sorted(unique,key=lambda a:(struct.unpack_from('<I',a,8)[0],a)))

def tests(data):
    tags=Counter()
    chunks=[]
    pos=0
    while pos<len(data):
        n,m,tag=struct.unpack_from('<III',data,pos)
        end=pos+8+4*(n+m)
        assert n<=640 and m<=640 and end<=len(data)
        if tags[tag]%24==0 or len(chunks[-1][2])>7000:
            chunks.append([tag,tags[tag],b''])
        chunks[-1][2]+=data[pos:end]
        tags[tag]+=1
        pos=end
    private=Path('oracle/private.lsrk').read_text()
    text=private+Path('oracle/replay.lsrk').read_text()
    for tag,i,chunk in chunks:
        lit=''.join(f'\\x{x:02x}' for x in chunk)
        text+=f'\npub fn test_la_lengths_{tag}_{i}() -> u32:\n\treturn la_lengths_replay(b"{lit}")\n'
    path=out/'replay.lsrk'
    path.write_text(join()+text)
    report=json.loads(run(laser,'test',path,'--json'))
    assert report['ok'] and report['passed']==len(chunks)+private.count('fn test_la_') and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    e['rung2']=dict(passed=report['passed'],failed=report['failed'],vectors=sum(tags.values()),tags=tags,batches=len(chunks),private=private.count('fn test_la_'),arms=report['arms'])
    print(e['rung2'],flush=True)

def main():
    if len(sys.argv)==1:
        e['compiler_pin']=compiler()
        e['compiler_sha256']=binary_hash()
        e['exact3_pin']=os.environ.get('EXACT3_PIN') or re.search(
            r'[0-9a-f]{40}', Path('../../../PORTING.md').read_text()).group()
    src=out/'lengths.lsrk'
    src.write_text(join()+(Path('oracle/bench.lsrk').read_text() if 'bench' in sys.argv else ''))
    e['rung1']={}
    for target in ['native64','wasm32']:
        result=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert result['ok'] and result['lean_certify_ok']
        approved,total=result['lean_approved_sites'],result['lean_total_sites']
        e['rung1'][target]=dict(approved=approved,residual=total-approved)
        flags=['--emit-abi',out,'--static-lib',out/'liblengths.a'] if target=='native64' else ['-o',out/'lengths.wasm']
        run(laser,'build',src,'--target='+target,'--release','--lean',*flags)
    if 'bench' in sys.argv:
        from bench import baseline
        return baseline(out,run,generator)
    if 'build' in sys.argv: return
    if 'refresh' not in sys.argv:
        from adapter.overlay import capture, integrated, ws
        from mutants import reject
        with open('coverage.csv') as f:
            coverage=list(csv.DictReader(f))
        assert len(coverage)==5
        for row in coverage:
            path=rust/row['rust_path']
            assert len(path.read_bytes().split(b'\n'))==int(row['rust_lines'])
            assert all(Path(k).is_file() for k in row['k_paths'].split())
        e['rust_files']={r['rust_path']:hashlib.sha256((rust/r['rust_path']).read_bytes()).hexdigest() for r in coverage}
        e['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
        e['rustc']=run('rustc','--version',cwd=rust).decode().strip()
        e['stock']=ws.suite(rust,'exact-layout','--','--include-ignored')
        e['trace']=capture()
        assert e['stock']['passed']==e['trace']['passed'] and e['trace']['ignored']==0
    data=generate()
    (out/"vectors.bin").write_bytes(data)
    run("node","oracle/wasm.mjs",out/"lengths.wasm",out/"vectors.bin")
    tests(data)
    path=Path('oracle/vectors.xz')
    if 'refresh' in sys.argv:
        (out/'vectors.xz').write_bytes(lzma.compress(data))
        return
    assert lzma.decompress(path.read_bytes())==data
    e['rung2'].update(wasm32=e['rung2']['vectors'],sha256=hashlib.sha256(data).hexdigest(),
        core='RUSTFLAGS=--cfg exact_core_no_std for oracle/core.rs')
    e['rung2']['parser']=parser_sweep()
    e['rung2']['mutations']=reject(src.read_text(),laser,out)
    e['rung2']['mutations_rejected']=len(e['rung2']['mutations'])
    e['rung2']['mutation_commands']=[
        'laser build changed.lsrk --release --lean --target=wasm32 -o changed.wasm',
        'node oracle/wasm.mjs changed.wasm vectors.bin',
        'laser test changed.lsrk --json for private cases']
    e['rung3']={'suites':integrated(),'commands':[
        'clang --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING -ffp-contract=off -std=c11 -O3 -c lengths.c -o wasm/lengths.o',
        'llvm-ar rcs wasm/liblengths.a wasm/lengths.o',
        'rustc --edition=2024 --crate-name=lengths_k --crate-type=rlib -Copt-level=3 lengths.rs -Lnative=. -lstatic=lengths -o liblengths_k.rlib',
        'repeat with wasm archive and --target wasm32-unknown-unknown',
        'oracle/adapter/overlay.py links the generated bindings using per-target Cargo rustflags']}
    suites=e['rung3']['suites']
    assert suites[0]['passed']==e['stock']['passed'] and suites[1]['passed']>0 and not any(s['ignored'] for s in suites)
    from adapter.overlay import bindings
    flags=bindings()
    exe=generator('check',out/'adapter',env={**os.environ,**flags},flags=('--target-dir',out/'target-adapter'),link=[f'-Ldependency={out}'])
    assert run(exe,out/'inputs')==(out/'stock.bin').read_bytes()
    assert run(exe,'--selection')==(out/'selection.bin').read_bytes()
    e['rung3']['selection_matched_libm']=True
    e['rung3']['public_generator_matched']=True
    from adapter.bypass import check as bypass
    e['rung3']['bypass']=bypass(ws,generator,run,flags)
    e['rung3']['commands'].append('rerun $OUT/bypass with LENGTHS_SKIP empty and then each binding name')
    assert binary_hash()==e['compiler_sha256'], 'compiler executable changed during check'
    e['passed']=True

if __name__=='__main__':
    try: main()
    finally:
        if len(sys.argv)==1:
            path=out/'evidence.json'
            path.write_text(json.dumps(e,indent=2)+'\n')
            shutil.copyfile(path,root/'evidence.json')
            print('Evidence written to',path)

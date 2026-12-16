import parity, scalar
from pathlib import Path
import os, re, subprocess
from publications import literal
here=Path(__file__).parent.resolve()
def diagnostics(game,work,rlib,deps):
    source=(game/'core/tests/publications.rs').read_text()
    # Invoke the absent-reader case, keeping the actual test body intact.
    (work/'messages.rs').write_text(source.replace('#[test]','')+(here/'diagnostics.rs').read_text())
    subprocess.run(['rustc','--edition=2021',work/'messages.rs','--extern',
        f'exact_game_core={rlib}',*deps,'-o',work/'messages'],
        cwd=game,check=True)
    return subprocess.check_output([work/'messages'],text=True)

def cases(messages,records):
    for i,line in enumerate(records.splitlines()):
        if line.startswith('retirement'):
            dead,count=re.findall(r'dead=(\w+): (\d+)',line)[0]
            n=int(count) if dead=='true' else int(count)//2
            args=f'n: {n}, expected: {count}, dead: {dead}'
            yield f'pub fn test_gc_looks_cleanup_{i}() -> bool:'
            yield f'\treturn gc_looks_test_cleanup({args}, bulk: false) and not gc_looks_test_cleanup({args}, bulk: true)'
        if not line.startswith('fields='): continue
        n,copies,seed=re.fullmatch(r'fields=(\d+) copied=(\d+) bound=0 seed=(\w+)',line).groups()
        yield f'pub fn test_gc_looks_fields_{i}() -> bool:'
        yield f'\treturn gc_looks_test_counted(n: {n}, seed: {seed}, expected: {copies})'
    shapes=['Array(F32, 5)','Array(U32, 4)']
    assert len(shapes)==len(messages.splitlines())
    for i,(shape,msg) in enumerate(zip(shapes,messages.splitlines())):
        yield f'pub fn test_gc_looks_mismatch_{i}() -> bool:'
        yield f'\treturn gc_looks_test_error(requested: b"{shape}", expected: {literal(msg.encode())})'

def check(lib,game,work,rlib,deps,records,laser):
    messages=diagnostics(game,work,rlib,deps)
    assert messages==(here/'messages.txt').read_text()
    fixture=(here/'retirement.lsrk').read_text()+(here/'fixtures.lsrk').read_text()+'\n'.join(cases(messages,records))+'\n'
    import spare
    trace=spare.harvest(game,work,rlib,deps)
    assert trace==(here/'spare.txt').read_text()
    fixture+='\n'.join(spare.replay(trace))+'\n'
    scalar_cases=scalar.check(game,work,rlib,deps)
    fixture+=scalar.replay()
    edges=sorted(here.glob('edges_*.lsrk'))
    fixture+=''.join(p.read_text()+'\n' for p in edges)
    path=work/'fixture.lsrk'
    path.write_text(lib+fixture)
    (work/"fixture-clean.lsrk").write_text(lib+fixture)
    count=parity.check(laser,work,path.name)
    path.write_text(lib+fixture.replace('pub fn test_gc_looks_', '@export_abi\npub fn test_gc_looks_'))
    assert count==fixture.count('pub fn test_gc_looks_')
    with (work/'fixtures.log').open('w') as stream:
        subprocess.run([laser,'build',path.name,'--target=wasm32','--release','--lean','-o','replay.wasm'],cwd=work,stdout=stream,check=True)
    subprocess.run(['node',here/'wasm.mjs',str(count)],cwd=work,check=True)
    edits=[('s.cursor=gc_looks_retire_next(cursor: s.cursor, total: s.releases)', 's.cursor=s.releases'),
           ('count: s.free_count)', 'count: 0)'),('rows[dest+8]=rows[dest+7]','rows[dest+8]=edits[at+8]'),
           ('if pos==GC_LOOKS_NONE: return GcLooksRead(status: 0','if pos==GC_LOOKS_NONE: return GcLooksRead(status: 2'),
           ('part: b", requested "','part: b", wanted "')]
    edits.append(('while as_u64(peak)>4*as_u64(after):', 'while as_u64(peak)>5*as_u64(after):'))
    edits.append(('if delay: return replayed','if false: return replayed'))
    edits.append(('data[at+2]=1-data[at+2]', 'data[at+2]=data[at+2]'))
    edits.append(('if slot+1<live: r.action=4','if slot+1>live: r.action=4'))
    edits.append(('batch.cursor=batch.cursor+1','batch.cursor=batch.cursor+2'))
    edits.append(('slot: batch.names)', 'slot: slot)'))
    edits.append(('part: b"cannot decode publication', 'part: b"could not decode publication'))
    edits.append(('visible=row.changed==serial and row.before.token!=0','visible=row.before.token!=0'))
    edits.append(('born=mapped.version','born=serial'))
    for old,new in edits:
        assert old in lib
        path.write_text(lib.replace(old,new)+fixture)
        parity.check(laser,work,path.name,fault='test_gc_looks_')
    return dict(cases=count,scalar_frames=scalar_cases,spare_records=len(trace.splitlines()),wasm=count,boundaries=[p.name for p in edges],mutations=edits,commands=['rustc messages.rs (see fixtures.py)','./messages','rustc spare.rs (see spare.py)','./spare','rustc scalar.rs (see scalar.py)','./scalar','laser test fixture.lsrk',
        'laser build fixture.lsrk --target=wasm32 --release --lean -o replay.wasm','node oracle/wasm.mjs','laser test fixture.lsrk for each mutation'])

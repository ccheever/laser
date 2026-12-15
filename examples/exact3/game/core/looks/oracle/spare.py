from pathlib import Path
import os,subprocess
here=Path(__file__).parent.resolve()
def harvest(game,work,rlib,deps):
    source=(game/'core/tests/spare.rs').read_text()+(here/'spare.rs').read_text()
    (work/'spare.rs').write_text(source)
    subprocess.run(['rustc','--edition=2021','-O','-Cdebug-assertions=yes',work/'spare.rs','--extern',
        f'exact_game_core={rlib}',*deps,'-o',work/'spare'],cwd=game,check=True,env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'))
    return subprocess.check_output([work/'spare'],text=True)

def replay(raw):
    yield (here/'spare.lsrk').read_text()
    for line in raw.splitlines():
        n,seed,op,work,added,removed=line.split()
        if op=='0':
            yield f'pub fn test_gc_looks_spare_{n}_{seed}() -> bool:'
            size=int(n)
            capacity=2*(6+2*(size//32+1))+8+22*(size//256+1)
            yield f'\tvar maps: FixedArray[u32, {capacity}]=fixed_new()'
        if seed=='measure':
            turn=0 if op=='0' else 1 if int(op)<3 else 2 if int(op)%2 else 3
            yield f'\tlet r{op}=gc_looks_spare_present(edit maps: maps.as_mut_slice(), n: {n}, op: {turn}, delay: false)'
            yield f'\tif r{op}.replayed!={work} or r{op}.added!={added} or r{op}.removed!={removed}: return false'
            if op=='20': yield '\treturn true'
            continue
        yield f'\tlet r{op}=gc_looks_spare_present(edit maps: maps.as_mut_slice(), n: {n}, op: {op}, delay: {seed})'
        yield f'\tif r{op}.replayed!={work} or r{op}.added!={added} or r{op}.removed!={removed}: return false'
        if op in ('0','4'):
            yield f'\tif r{op}.replayed>3*as_u64(r{op}.added+r{op}.removed)+4: return false'
        elif seed=='true' and op=='2':
            yield f'\treturn r{op}.replayed>4'
        else:
            yield f'\tif r{op}.replayed>4: return false'
        if op=='5': yield '\treturn true'

from pathlib import Path
import tempfile,subprocess,os,sys
from source import source
import maps,trace,re,shutil

def literal(values,width=1):
    return 'b"'+''.join('\\x%02x'%x for v in values for x in v.to_bytes(width,'little'))+'"'

def main(name,seed=None):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        path=Path(d)
        import owners
        confirm=sys.argv[2:]==['confirm']
        if name in owners.units:
            return owners.probe(path,name,seed,confirm)
        s=source()
        if name in ['index','readers','roots','owner']:
            tests=maps.suite(literal)
            s=s[:s.index('record CpRowsChain:')]+s[s.index('record CoreColumnRead:'):s.index('// Plan the transfer')]
        elif any(name==helper for _,_,helper in owners.units.values()):
            _,types,helper=next(unit for unit in owners.units.values() if unit[2]==name)
            s=Path(types+'.lsrk').read_text()+'\n'+owners.inline(Path(helper+'.lsrk').read_text())
            tests=Path('oracle',name+'.lsrk').read_text()
        elif name=='page_views':
            s=s[:s.index('record CpRowsChain:')]+''.join(Path(p).read_text() for p in ['vendor/data/projection.lsrk','vendor/regions/delivered.lsrk','append.lsrk','page_views.lsrk'])
            tests=Path('oracle/page_views.lsrk').read_text()
        elif name=='key':
            s=s[:s.index('record CpRowsChain:')]+Path('key.lsrk').read_text()
            tests=Path('oracle/key.lsrk').read_text()
        elif name=='moves':
            s=Path('runs.lsrk').read_text()+Path('install.lsrk').read_text()+Path('moves.lsrk').read_text()
            tests=Path('oracle/moves.lsrk').read_text()
        elif name=='grouping':
            s=s[:s.index('record CpRowsChain:')]+s[s.index('fn cp_rows_pair'):s.index('fn cp_rows_blank')]+Path('remade.lsrk').read_text()+Path('site_types.lsrk').read_text()+owners.inline(Path('grouping.lsrk').read_text())
            tests=Path('oracle/grouping.lsrk').read_text()
        elif name=='sequence':
            s=Path('runs.lsrk').read_text()+Path('sequence.lsrk').read_text()
            tests=Path('oracle/sequence.lsrk').read_text()
        elif name=='walk':
            s=s[:s.index('record CpRowsChain:')]+Path('walk.lsrk').read_text()
            tests=Path('oracle/walk.lsrk').read_text()
        else:
            tests=trace.suite(literal,name)
            spec=Path('oracle/decisions.lsrk').read_text()
            tests+=re.search(r'pub fn test_cp_rows_'+name+r'\(.*?(?=\npub fn|\Z)',spec,re.S)[0]
            if name=="runs":tests+=Path("oracle/run_edges.lsrk").read_text()
            base=s[:s.index('record CpRowsChain:')]
            if name=='append':
                s=base+'\n'.join(Path(p).read_text() for p in ['vendor/data/projection.lsrk','vendor/regions/delivered.lsrk','append.lsrk'])
            elif name=='remade':
                s=base+s[s.index('fn cp_rows_pair'):s.index('fn cp_rows_blank')]+Path('remade.lsrk').read_text()
            else:
                s=s[:s.index('record CoreColumnRead:')]+Path('install.lsrk').read_text()+Path('turn.lsrk').read_text()
        if name=='owner':s+=Path('owner.lsrk').read_text()
        if seed:
            assert s.count(seed[0])==1,seed
            s=s.replace(*seed)
        if name=='owner':
            (path/'store.lsrk').write_text(s)
            shutil.copy('oracle/adapter/audit.rs',path)
            subprocess.run([os.environ['LASER'],'build','store.lsrk','--release','--lean','--owner','CpRowsIndex','--emit-abi','abi','--static-lib','abi/librowstore.a'],cwd=d,check=True)
            subprocess.run(['rustc','--edition=2021','audit.rs','-L','abi','-lstatic=rowstore'],cwd=d,check=True)
            subprocess.run(['./audit'],cwd=d,check=True,timeout=8,stderr=subprocess.PIPE if seed else None)
            if confirm:
                import snapshots
                shutil.copy(Path(os.environ['CARGO_TARGET_DIR'])/'cp_rows/walk.rs',path)
                snapshots.exercise(path)
            return
        (path/'test.lsrk').write_text(s+tests)
        if confirm:
            subprocess.run([os.environ['LASER'],'test','test.lsrk','--pilot-fuel','200000000'],cwd=d,check=True)
            return
        subprocess.run([os.environ['LASER'],'build','test.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm'],cwd=d,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve()],cwd=d,check=True,timeout=8,stderr=subprocess.PIPE if seed else None)


seeds={
    'cohort':('dst[0]=as_u64(f.outer)','dst[0]=as_u64(f.region)'),
    'page_views':('if action==1: return 2','if action==1: return 3'),
    'key':('bits: true)==1','bits: false)==1'),
    'patch':('if found!=0: return found','if found==0: return found'),
    'patch_store':('if end<as_u64(start)','if end>as_u64(start)'),
    'moves':('if a!=b: positions','if a==b: positions'),
    'grouping':('if j!=i and candidate.name==prev:', 'if j!=i and candidate.name!=prev:'),
    'sequence':('visits[3*i+1]=as_u64(i)','visits[3*i+1]=0'),
    'payload':('return meta.key','return meta.body'),
    'retained':('before>meta.body','before>=meta.body'),
    'roots':('root.epoch=slot.epoch+1','root.epoch=slot.epoch+2'),
    'readers':('if skip<size:', 'if skip<=size:'),
    'index':('return last\n','return absent\n'),
    'owner':('return cp_rows_count(tree: root.tree, nodes:, cell:)','return 0'),
    'runs':('cursor[3]=length-added-1','cursor[3]=length-added'),
    'install':('capacity>=length','capacity>length'),
    'remade':('if total>limit:', 'if total>=limit:'),
    'append':('if id>deriving or','if id>=deriving or'),
    'turn':('if values[at]<v:', 'if values[at]>v:'),
    'walk':('selected=end-1','selected=head'),
}

def check(entries):
    for name,pair in seeds.items():
        try:
            main(name,pair)
        except subprocess.CalledProcessError as e:
            # Compile errors and timeouts cannot count as runtime detections.
            assert e.cmd[0] in ('./audit','node') or e.cmd[0].endswith('_checks'),e
            assert b'panicked' in e.stderr or b'Error: laser_test_cp_rows' in e.stderr,e.stderr
            row=dict(command='python3 -B oracle/mutant.py '+name+' seed',
                     exit=e.returncode,mutation=list(pair),refused=True)
            print(row,flush=True)
            entries.append(row)
        else:
            raise AssertionError((name,pair))

if __name__=='__main__':
    main(sys.argv[1],seeds[sys.argv[1]] if sys.argv[2:]==['seed'] else None)

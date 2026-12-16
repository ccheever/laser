"""Compare closed game specializations with traces from the unmodified core."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
from extra import literals

here=Path(__file__).resolve().parent
home=here.parent
subjects=['pair','field','batch','staging','copies','cleanup','machine','readers','instances','declarations']


def tool_hashes():
    result={}
    for name,key in [('LASER','compiler_sha256'),('LASER_LEAN_CHECK','lean_checker_sha256')]:
        path=shutil.which(os.environ[name])
        if not path: raise FileNotFoundError(name)
        result[key]=hashlib.sha256(Path(path).read_bytes()).hexdigest()
    return result


def fixture(name, game):
    rust=game/'core/src/tests'
    src=(here/(name+'.rs')).read_text()
    if name=='pair': return src
    if name=='fixes':
        return (game/'core/tests/present_fixes.rs').read_text()+'\n'+src
    if name in ('batch','staging'):
        field=(game/'core/tests/present_cost.rs').read_text()
        start=field.index('use exact_game_core::*;')
        return src.replace('// FIELD',field[start:field.index('#[cfg(debug_assertions)]',start)])
    if name=='copies':
        s=(rust/'present_prepare.rs').read_text()
        scene=s[s.index('#[derive('):s.index('#[derive(PartialEq)]\nstruct Snapshot')]
        scene=scene.replace('use crate::*;', 'use exact_game_core::*;')
        control=s[s.index('#[derive(Default)]\nstruct Control'):s.index('fn preparation_atomic')]
        return src.replace('// SCENE',scene).replace('// CONTROL',control)
    if name=='cleanup':
        s=(game/'core/src/present.rs').read_text()
        start=s.index('while let Some(&i) = self.active.last()')
        return src.replace('// LOOP',s[start:s.index('self.staging.retire();',start)])
    if name=='machine':
        s=(rust/'present_machine.rs').read_text()
        compare=s[s.index('#[derive('):s.index('fn comparison<')]
        allocate=s[s.index('#[derive(Debug, Default)]'):s.index('fn cleanup_retry<')]
        return src.replace('// COMPARE',compare).replace('// ALLOCATE',allocate)
    if name=='readers':
        outside=(game/'core/tests/present_fixes.rs').read_text()
        return (game/'core/tests/gather.rs').read_text()+'\n'+src.replace('// OUTSIDE',outside)
    if name=='declarations':
        scope=(game/'core/src/present/scopes.rs').read_text()
        start=scope.index('pub(super) fn declare(')
        declare=scope[start:scope.index('\n}',start)].replace('pub(super) fn','fn')
        case=(rust/'scope_turns.rs').read_text()
        sizes=case.split('for (round, n) in ')[1].split('.into_iter()')[0]
        return src.replace('// DECLARE',declare).replace('SIZES',sizes)
    raise ValueError(name)


def declaration_cases(lines):
    streams={}
    for line in lines:
        if line.startswith('work '):
            _,n,holds=line.split()
            yield f'gc_frames_decl_work(n: {n}, holds: {holds})'
            continue
        _,seed,turn,n,indexed,items=line.split(' ',5)
        rows=json.loads(items)
        assert len(rows)==2*int(n)
        rounds=streams.setdefault(seed,[])
        assert len(rounds)==int(turn)
        rounds.append([int(n),int(indexed=='true'),*rows])
    assert set(streams)=={'0','3'}
    for seed,rounds in streams.items():
        assert len(rounds)==5
        data=literals([v for row in rounds for v in row])
        yield f'gc_frames_decl_rounds(seed: {str(seed=="3").lower()}, trace: {data})'


def instance_cases(lines):
    for line in lines:
        kind,*fields=line.split()
        if kind=='retain':
            n,prefix,seed,replayed,judgments,probes,writes=fields
            yield f'gc_frames_retained_work(n: {n}, prefix: {prefix}, seed: {seed}, replayed: {replayed}, judgments: {judgments}, probes: {probes}, writes: {writes})'
        else:
            assert kind=='arrive'
            n,ratio,repeat,bound,exceeded=fields
            yield f'gc_frames_arriving(n: {n}, ratio: {ratio}, repeat: {repeat}, bound: {bound}, exceeded: {exceeded})'


def reader_cases(lines):
    for line in lines:
        if line.startswith('discovery '):
            _,n,excess,hits,pages,rows=line.split()
            yield f'gc_frames_discovery(n: {n}, excess: {excess}, hits: {hits}, pages: {pages}, rows: {rows})'
            continue
        if line.startswith('members '):
            _,n,mode,count,bounded=line.split()
            yield f'gc_frames_movers(n: {n}, mode: {mode}, expected: {count}, bounded: {bounded})'
            continue
        n,scan,expected,high=line.split()
        yield f'gc_frames_range_law(n: {n}, scan: {scan}, expected: {expected}, high: {high})'


def machine_cases(lines):
    pictures={}
    releases={}
    for line in lines:
        if line.startswith('compare '):
            _,route,full,v,fail,*fields=line.split()
            trace=pictures.setdefault((int(route),full),[])
            trace.extend([int(v),int(fail=='true'),*map(int,fields)])
        else:
            _,n,changed,again,phase,items=line.split(' ',5)
            phases=releases.setdefault((int(n),changed,again),{})
            phases[int(phase)]=json.loads(items)
    assert len(pictures)==len(releases)==8
    for (route,full),trace in pictures.items():
        assert len(trace)==32
        for seed in ['false','true']:
            yield ('not ' if seed=='true' else '')+f'gc_frames_compare_run(route: {route}, full: {full}, seed: {seed}, trace: {literals(trace)})'
    for (n,changed,again),phases in releases.items():
        assert list(phases)==([0,1,2,3,4] if again=='true' else [0,2,3,4])
        trace=literals([v for phase in phases.values() for v in phase])
        for seed in ([0,1,2] if (n,changed,again)==(2,'false','false') else [0]):
            yield ('not ' if seed else '')+f'gc_frames_retry_run(n: {n}, changed: {changed}, again: {again}, seed: {seed}, trace: {trace})'


def copy_cases(lines):
    while lines:
        kind,at,base,*_=lines[0]
        n=3 if kind<=2 else 4
        trace=[]
        for j in range(n):
            op,k,start,v,remove,*row=lines.pop(0)
            assert (op,k,start)==(kind,at,base)
            assert v==base+10*min(j,n-2) and remove==int(kind==4 and j>=2)
            assert len(row)==23 and (row[3]<255 or row[3]==0xffffffff)
            if row[3]==0xffffffff: row[3]=255
            trace.extend(row)
        yield f'gc_frames_try_copies(kind: {kind}, at: {at}, base: {base}, trace: {literals(trace)})'


def replay(name):
    lines=(here/(name+'.txt')).read_text().splitlines()
    tests=[(here/(name+'.lsrk')).read_text()]
    if name=='field': return tests[0]
    if name=='pair':
        calls=[]
        for line in lines:
            heads,x,y=line.split('|')
            i,j,k,l,result=heads.split()
            left=literals(json.loads(x))
            right=literals(json.loads(y))
            calls.append(f'gc_frames_pair(limit: 4294967295, left_namespace: {i}, left_index: {j}, left: {left}, right_namespace: {k}, right_index: {l}, right: {right})=={result}')
    elif name=='batch':
        calls=[]
        for start in range(0,len(lines),5):
            data=[json.loads(line) for line in lines[start:start+5]]
            n=data[0][0]
            assert len(data)==5 and all(len(item)==4+2*n and item[0]==n for item in data)
            trace=literals([v for item in data for v in item[1:]])
            calls.append(f'gc_frames_batch_trace(n: {n}, expected: {trace})')
    elif name=='staging':
        tests.append((here/'fixes.lsrk').read_text())
        calls=[]
        for start in range(0,len(lines),9):
            data=[list(map(int,line.split())) for line in lines[start:start+9]]
            n=data[0][0]
            assert len(data)==9 and all(item[0]==n for item in data)
            trace=literals([v for item in data for v in item[1:]])
            calls.append(f'gc_frames_field_trace(n: {n}, expected: {trace})')
        for row in (here/'keys.txt').read_text().splitlines():
            raw=json.loads(row.split('|')[-1])
            calls.append(f'gc_frames_key_roundtrip(key: {literals(raw)})')
        # Use the joined conflict decision for mixed Look types.
        tests.append((home/'publish.lsrk').read_text().split('@export_abi')[1])
        scope,mixed,entity,*runs=(here/'fixes.txt').read_text().splitlines()
        parts,key=scope.split('|')
        ns,index=parts.split()
        owner=f'namespace: {ns}, index: {index}, key: {literals(json.loads(key))}'
        for record in [mixed,entity]:
            kind,refused=record.split()
            instance='true' if kind=='mixed' else 'false'
            calls.append(f'gc_frames_initial_conflict({owner}, instance: {instance}, refused: {refused})')
        branch=[list(map(int,r.split())) for r in (here/'outside.txt').read_text().splitlines() if r.startswith('6 ')]
        assert len(branch)==4
        calls.append(f'gc_frames_branch(trace: {literals([v for row in branch for v in row])})')
        for line in runs:
            instance,full,seed,remove,answer=line.split()
            calls.append(f'gc_frames_competition({owner}, instance: {instance}, full: {full}, seed: {seed}, remove: {remove}, refused: {answer})')
    elif name=='copies':
        # The private Looks helpers are joined verbatim, as in the Core build.
        core=Path(os.environ.get('FRAMES_CORE',home.parent))
        types=(core/'types.lsrk').read_text()
        tests.append(types[types.index('record GcSpan:'):types.index('record GcHandle:')])
        tests.append((core/'looks/rows.lsrk').read_text().split('fn gc_looks_serial(')[0])
        tests.append((core/'looks/proof.lsrk').read_text().split('fn gc_looks_unlike_row(')[0])
        calls=copy_cases(list(map(json.loads,lines)))
    elif name=='declarations':
        calls=declaration_cases(lines)
    elif name=='instances':
        calls=instance_cases(lines)
    elif name=='readers':
        tests.append((here/'table.lsrk').read_text())
        calls=list(reader_cases(lines))
        for line in (here/'table.txt').read_text().splitlines():
            n,retained,pages,live,peak,full=line.split()
            calls.append(f'gc_frames_shrinking(n: {n}, retained: {retained}, pages: {pages}, live: {live}, peak: {peak}, full: {full})')
    elif name=='machine':
        calls=machine_cases(lines)
    elif name=='cleanup':
        trace=[]
        for i,line in enumerate(lines):
            flags,n,drops,actions=line.split(' ',3)
            assert (int(flags),int(n))==divmod(i,4)
            ops=json.loads(actions)
            assert len(ops)<=8
            trace.extend([int(drops),len(ops),*ops,*([0]*(8-len(ops)))])
        assert len(trace)==2560
        return tests[0].replace('CLEANUP_DATA',literals(trace))
    else:
        raise ValueError(name)
    for i,call in enumerate(calls):
        tests.extend([f'pub fn test_gc_frames_{name}_{i}() -> bool:',f'\treturn {call}'])
    return '\n'.join(tests)+'\n'


def providers(name):
    if name=='readers':
        core=Path(os.environ.get('FRAMES_CORE',home.parent))
        return [core/'shared'/(part+'.lsrk') for part in ('meter','versions','fetch','loan','effective','markcache','banks','depusers')]
    if name=='pair':
        core=Path(os.environ.get('FRAMES_CORE',home.parent))
        return [core/'shared'/(part+'.lsrk') for part in ('payload','instance')]
    if name not in {'batch','staging','copies','declarations','machine','instances','field'}: return []
    core=Path(os.environ.get('FRAMES_CORE',home.parent))
    sources=[core/'shared'/(part+'.lsrk') for part in ('look_buffer','boxes','equality','declaration')]
    if name in ('staging','instances','field'):
        sources.extend(core/'shared'/(part+'.lsrk') for part in
                       ('typed','arguments','calls','presentation','payload','instance'))
    if name=='declarations': sources.append(core/'shared/banks.lsrk')
    if name=='copies': sources.extend(core/'shared'/(part+'.lsrk') for part in ('banks','until','proof','typed','meter','owner','payload','instance'))
    if name in ('instances','field'): sources.append(home/'staging.lsrk')
    return sources


def link(name):
    # Imports resolve beside the entry point. Keep the lead's source as
    # the only definition, even when running from a mutation workspace.
    for source in providers(name):
        path=Path(source.name)
        if not path.exists(): shutil.copyfile(source,path)
        assert path.read_bytes()==source.read_bytes()


def digest(name):
    sha=hashlib.sha256()
    for path in providers(name): sha.update(path.read_bytes())
    if name=='field':
        for src in ['field.txt','field.py','field.mjs','watch.h','field.c']:
            sha.update((here/src).read_bytes())
    if name=='pair': sha.update((here/'owners.rs').read_bytes())
    if name=='machine': sha.update((home/'cleanup.lsrk').read_bytes())
    for part in [(home/(name+'.lsrk')).read_bytes(),replay(name).encode()]:
        sha.update(part)
    return sha.hexdigest()


def check(name, check_cases, full):
    link(name)
    src=home/(name+'.lsrk')
    if name=='machine': shutil.copyfile(home/'cleanup.lsrk','cleanup.lsrk')
    shutil.copyfile(src,src.name)
    tests=replay(name)
    n=check_cases(tests)
    if not full: return
    witnesses=[]
    for i,row in enumerate(csv.DictReader((here/(name+'.tsv')).open(),delimiter='\t')):
        assert row['file']==src.name
        lines=src.read_text().splitlines(True)
        line=int(row['line'])-1
        assert row['was'] in lines[line]
        lines[line]=lines[line].replace(row['was'],row['became'].replace('(removed)',''),1)
        # A skipped operation leaves its import unused. Eliminate only
        # that name so a compiler diagnostic cannot count as a witness.
        if row['was'].startswith('gc_buffer_stage('):
            lines[0]=lines[0].replace(', gc_buffer_stage,',',')
        if row['was'].startswith('gc_calls_present('):
            lines=[s.replace(', gc_calls_present\n','\n') for s in lines]
        Path(src.name).write_text(''.join(lines))
        cmd=[os.environ['LASER'],'test','tests.lsrk']
        result=sp.run(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True,timeout=300)
        Path(f'mutant{i}.log').write_text(result.stdout)
        failures=re.findall(r'FAIL (test_gc_frames_\w+):',result.stdout)
        assert result.returncode and failures,(row,result.stdout[-800:])
        witnesses.append(dict(row,line=line+1,witness=failures[0]))
    shutil.copyfile(src,src.name)
    assert witnesses
    return dict(tests=n,sha256=digest(name),witnesses=witnesses)


def build(run):
    # These games implement test-local Looks. Keep their arena functions
    # inside the graph, reachable through the scalar replay roots only.
    counts={}
    for name in subjects:
        link(name)
        shutil.copyfile(home/(name+'.lsrk'),name+'.lsrk')
        app=name+'_game.lsrk'
        Path(app).write_text(replay(name).replace('pub fn test_gc_','@export_abi\npub fn test_gc_'))
        counts[name]={}
        for target in ['native64','wasm32']:
            flag='--target='+target
            result=json.loads(run(1,os.environ['LASER'],'verify',app,'--lean',flag,'--json'))
            assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
            approved=result['lean_approved_sites']
            counts[name][target]=dict(approved=approved,residual=result['lean_total_sites']-approved)
            args=['--emit-abi',name+'_abi'] if target=='native64' else ['-o',name+'.wasm']
            if name in ('field','pair','staging') and target=='native64': args.extend(['--static-lib','lib'+name+'.a'])
            run(1,os.environ['LASER'],'build',app,'--release','--lean',flag,*args)
    print(counts,flush=True)
    return counts


def sample(name, witnesses):
    """Cover every surviving decision in the recorded sweep."""
    folder=here/'mutations/seams'
    if not (folder/(name+'.tsv')).exists(): folder=here/'mutations/update6'
    rows=list(csv.DictReader((folder/(name+'.tsv')).open(),delimiter='\t'))
    assert rows and all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
    def key(r):
        return int(r['line']),r['was'],r['became']
    live=set(map(key,witnesses))
    survivors=[key(r) for r in rows if r['result']=='SURVIVED']
    ledger=csv.DictReader((home/'mutation-survivors.tsv').open(),delimiter='\t')
    same={key(r) for r in ledger if r['file']==name+'.lsrk' and r['reason'].strip()}
    assert same.isdisjoint(live) and set(survivors)-live==same
    return dict(compiler_pin=(folder/'pin').read_text().strip(),
                sampled=len(rows),initially_refused=len(rows)-len(survivors),
                refused_on_replay=sum(k in live for k in survivors),equivalent=sum(k in same for k in survivors))

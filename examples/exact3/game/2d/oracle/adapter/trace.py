"""Record which ABI paths the unchanged Rust test binaries really use."""
from pathlib import Path
from collections import defaultdict,Counter
import os,re

def bindings(work):
    source=(work/'abi/g2.rs').read_text()
    notes=Path(__file__).with_suffix('.rs').read_text()
    names=[]
    calls=[]
    def inject(m):
        name=m[1]
        words='words' if name=='g2_encode_payload' else '&[]'
        idx=len(names)
        names.append(name)
        args=[]
        for param in m[2].split(', '):
            if not param: continue
            typ=param.split(': ')[1]
            if typ.startswith('&mut'): args.append('&mut []')
            elif typ=='&G2Held': args.append('&Default::default()')
            elif typ.startswith('&'): args.append('&[0;12]' if name=='g2_encode_payload' else '&[]')
            else: args.append('Default::default()')
        calls.append('let _=ffi::'+name+'('+','.join(args)+');')
        # Observe only *after* the native call. A skipped entry cannot
        # create its own witness by reaching the top of a Rust function.
        assert 'laser_'+name+'(' in m[3]
        visit=f'\n    super::g2_visit({idx},"{name}",{words});'
        probe={'g2_anchor':'tag,w,h,left,top,right,bottom,bw,bh,dx,dy','g2_rekey_y':'key as u32,(key>>32) as u32,bits','g2_hud_rect':'x,y,w,h'}.get(name)
        if probe: visit+=f'\n    #[cfg(probe)] crate::record("{name}",&[{probe}]);'
        # Only the isolated result-flow driver can change a successful
        # native answer. The ordinary overlay always consumes the real one.
        if probe:
            replacement={'g2_anchor':'crate::PLACEMENT','g2_rekey_y':'crate::KEY','g2_hud_rect':'!out_ret'}[name]
            visit+=f'\n    #[cfg(probe)] if crate::INJECT.get() {{out_ret={replacement};}}'
        seed='\n    #[cfg(bypass)] if super::SKIP.load(std::sync::atomic::Ordering::Relaxed)=='+str(idx)+' {return Ok(Default::default())}'
        return '#[track_caller]\n'+m[0].replace(m[3],seed+m[3]+visit)
    code=re.sub(r'^pub fn (g2_\w+)\((.*?)\) -> Result<\w+, LaserError> \{(\n(?:    .*\n)*?    let st = unsafe .*?;)$',inject,source,flags=re.M)
    assert 0<len(names)<=256 and 'g2_encode_payload' in names
    assert set(names)==set(re.findall(r'^pub fn (g2_\w+)\(',source,re.M))
    (work/'visits').mkdir()
    os.environ['G2_VISITS']=str(work/'visits')
    (work/'observed.rs').write_text(code+'\n'+notes)
    (work/'bypass.rs').write_text(code+"""
use std::sync::atomic::{AtomicU32,Ordering::Relaxed};
static SKIP:AtomicU32=AtomicU32::new(u32::MAX);
static HITS:[AtomicU32;256]=[const {AtomicU32::new(0)};256];
fn g2_visit(i:u32,_:&str,_:&[u32]){
    HITS[i as usize].fetch_add(1,Relaxed);
}
fn exercise(){
"""+'\n'.join(calls)+"""
}
fn main(){
    let expected="""+str(len(names))+"""usize;
    let missed=|| (0..expected).filter(|&i| HITS[i].swap(0,Relaxed)!=1).collect::<Vec<_>>();
    exercise();
    assert!(missed().is_empty(),"missing native call in unchanged control");
    let mut rejected=0;
    for i in 0..expected {
        SKIP.store(u32::try_from(i).unwrap(),Relaxed);
        exercise();
        assert_eq!(missed(),vec![i],"bypassed binding was credited");
        rejected+=1;
    }
    println!("{rejected}");
}
""")
    return len(names)

def collect(work,log,timing):
    visited=defaultdict(set)
    first={}
    for p in (work/'visits').iterdir():
        for line in p.read_text().splitlines():
            exe,test,name,*args=line.split('\t')
            visited[exe,test].add(name)
            if args:
                assert len(args)==12
                first[exe,test]=' '.join(args)
    rows=['package\tfile\ttest\tbindings']
    counts=Counter()
    inputs=[]
    keys={}
    for line in (log+'\nG2_TIMINGS\n'+timing).splitlines():
        if line=='G2_TIMINGS': group='2d'
        if 'Running unittests' in line:
            group='2d' if 'exact_game_2d' in line else 'tiles'
        if 'Running ' in line and '.rs (' in line:
            path=line.split(' (')[0].split()[-1]
            exe=Path(line.split(' (')[-1][:-1]).name
        if re.match(r'^test .* \.\.\. ok$',line):
            test=line.split()[1]
            keys[exe,test]=(group,path,test)
            names=visited.get((exe,test),set())
            counts[group+'_cases']+=1
            counts[group+'_visits']+=bool(names)
            rows.append('\t'.join([group,path,test,','.join(sorted(names)) or '-']))
            if (exe,test) in first:
                inputs.append((group,path,test,first[exe,test]))
    assert counts['2d_visits'] and counts['tiles_visits'] and inputs,counts
    counts['call_sites']=collect_sites(work,keys,visited)
    (work/'visits.tsv').write_text('\n'.join(sorted(rows[1:]))+'\n')
    (work/'payloads').write_text(''.join(row[-1]+'\n' for row in sorted(inputs)))
    counts['payload_cases']=len(inputs)
    return counts

def audit(work,root,coverage,result,delivery):
    """Tie the replay claims to post-call witnesses from this binary."""
    import csv
    with (work/'visits.tsv').open() as f:
        rows=list(csv.reader(f,delimiter='\t'))
    assert sum(x[0]=='2d' for x in rows)==result['packages']['exact_game_2d']['passed']+result['timing_passed']
    assert sum(x[0]=='tiles' for x in rows)==result['packages']['exact_game_tiles']['passed']
    def exports(src):
        return set(re.findall(r'^pub fn (g2_\w+)\(',src,re.M))
    units={'tests/fields/mod.rs':'fields::','tests/unit/particle_pending.rs':'pictures::particle_pending::'}
    # Mixed suites need a separate witness for each test. Seeing the shared
    # registration path must never stand in for a glyph, shape or sort call.
    with Path(__file__).with_name('required.tsv').open() as f:
        required={(p,t):set(names.split(',')) for p,t,names in csv.reader(f,delimiter='\t')}
    # A device opening can be mandatory or an optional tail of a CPU test.
    # A partial run must not receive credit for an unexecuted GPU operation.
    host=result['host']
    absent=set(map(tuple,host['skipped']))
    optional=set(map(tuple,host['optional_gpu']))
    actual={tuple(x[:3]) for x in rows}
    with (root/'oracle/visits.tsv').open() as f:
        baseline=list(csv.reader(f,delimiter='\t'))
    assert not absent&actual and optional<=actual
    assert actual|absent=={tuple(x[:3]) for x in baseline},'case selection differs from pinned suites'
    waived=absent|optional
    for _,path,test in waived: required.pop((path,test),None)
    baseline_sites=read_sites(root/'oracle/sites.tsv')
    live_sites=read_sites(work/'sites.tsv')
    expected={k:v for k,v in baseline_sites.items() if k not in waived}
    observed={k:v for k,v in live_sites.items() if k not in waived}
    for k in expected.keys()|observed.keys():
        assert expected.get(k)==observed.get(k),('adapter calls changed',k,expected.get(k),observed.get(k))
    cases={}
    for row in coverage:
        if row['kind']=='test': assert row['status']!='complete'
        if row['status']!='replayed': continue
        path=str(Path(row['rust_path']).relative_to('game/2d'))
        if path=='tests/unit/refusal.rs':
            assert delivery['unmodified_test'] and delivery['seeded_test']
            continue
        matches=[x for x in rows if x[0]=='2d' and
                 (x[1]==path or (path in units and x[2].startswith(units[path])))]
        matches=[x for x in matches if tuple(x[:3]) not in optional]
        incomplete=sum(1 for g,p,t in waived if g=='2d' and p==path)
        cases[path]=len(matches)
        assert len(matches)+incomplete==int(re.search(r'All (\d+)',row['notes'])[1])>0,path
        named=re.search(r'through (g2_\w+)',row['notes'])
        relevant=exports('\n'.join((root/p).read_text() for p in row['k_paths'].split()))
        for _,_,name,hits in matches:
            hit=set(hits.split(','))
            assert relevant & hit,(path,name)
            if named: assert named[1] in hit,(path,name,named[1])
            if not named and path!='tests/fields/mod.rs':
                expected=required.pop((path,name))
                assert expected<=hit,(path,name,expected-hit)
            if path=='tests/fields/mod.rs':
                assert 'g2_geometry' in hit or {'g2_sprite','g2_encode_payload'}<=hit,name
    assert not required,required
    direct={entry for *_,hits in rows for entry in hits.split(',') if entry!='-'}
    for seen in result['arrival'].values(): direct.update(seen)
    constants={'g2_payload_size','g2_quad','g2_kind','g2_band'}
    dedicated={'g2_refuse','g2_delivery_count'}
    src=(work/'g2.lsrk').read_text()
    internal={'g2_flat_size','g2_format','g2_place','g2_size_valid','g2_parallax_check','g2_encode_y','g2_pack'}
    # Only allow helpers actually called from the observed paths in the K join.
    reachable=direct.copy()
    bodies=dict(re.findall(r'^(?:pub )?fn (g2_\w+)(\(.*(?:\n[ \t].*)*)',src,re.M))
    while True:
        children={fn for name in reachable for fn in re.findall(r'\b(g2_\w+)\(',bodies[name])}
        if children<=reachable: break
        reachable.update(children)
    allowed=constants | dedicated | (internal & reachable)
    # Only paths whose entire baseline is unavailable can be absent.
    unavailable={n for x in baseline if tuple(x[:3]) in waived for n in x[3].split(',')}
    unavailable-={n for x in baseline if tuple(x[:3]) not in waived for n in x[3].split(',')}
    unavailable-=direct|{'-'}
    missing=exports(src)-direct-allowed-unavailable
    assert not missing,sorted(missing)
    return dict(unavailable=sorted(unavailable),direct=sorted(direct),internal=sorted(internal-direct),constants=sorted(constants),
                delivery=sorted(dedicated),cases=cases)

def collect_sites(work,keys,visited):
    """Resolve caller lines in the executed overlay to stable wrapper names."""
    from bisect import bisect_right
    modules={}
    counts=defaultdict(Counter)
    seen=defaultdict(set)
    for p in (work/'sites').iterdir():
        for row in p.read_text().splitlines():
            exe,test,entry,file,line,n=row.split('\t')
            if (exe,test) not in keys: continue
            if file not in modules:
                code=(work/'overlay/game/2d/src'/file).read_text()
                modules[file]=[(i,m[1]) for i,s in enumerate(code.splitlines(),1)
                               if (m:=re.search(r'\bfn (\w+)',s))]
            functions=modules[file]
            idx=bisect_right(functions,(int(line),'~'))-1
            assert idx>=0,(file,line)
            site=f'{file[:-3]}.{functions[idx][1]}/{entry[3:]}'
            counts[keys[exe,test]][site]+=int(n)
            seen[exe,test].add(entry)
    for case in keys:
        assert seen[case]==visited.get(case,set()),case
    with (work/'sites.tsv').open('w') as f:
        for case,sites in sorted(counts.items()):
            print(*case,','.join(f'{name}={n}' for name,n in sorted(sites.items())),sep='\t',file=f)
    return len({name for group in counts.values() for name in group})

def read_sites(path):
    import csv
    with path.open() as f:
        return {(group,file,test):calls for group,file,test,calls in csv.reader(f,delimiter='\t')}

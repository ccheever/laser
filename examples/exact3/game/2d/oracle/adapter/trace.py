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
            elif typ.startswith('&'): args.append('&[0;12]' if name=='g2_encode_payload' else '&[]')
            else: args.append('Default::default()')
        calls.append('let _=ffi::'+name+'('+','.join(args)+');')
        # Observe only *after* the native call. A skipped entry cannot
        # create its own witness by reaching the top of a Rust function.
        assert 'laser_'+name+'(' in m[3]
        visit=f'\n    super::g2_visit({idx},"{name}",{words});'
        seed='\n    #[cfg(bypass)] if super::SKIP.load(std::sync::atomic::Ordering::Relaxed) {return Ok(Default::default())}'
        return m[0].replace(m[3],seed+m[3]+visit)
    code=re.sub(r'^pub fn (g2_\w+)\((.*?)\) -> Result<\w+, LaserError> \{(\n(?:    .*\n)*?    let st = unsafe .*?;)$',inject,source,flags=re.M)
    assert 0<len(names)<=256 and 'g2_encode_payload' in names
    assert set(names)==set(re.findall(r'^pub fn (g2_\w+)\(',source,re.M))
    (work/'visits').mkdir()
    os.environ['G2_VISITS']=str(work/'visits')
    (work/'observed.rs').write_text(code+'\n'+notes)
    (work/'bypass.rs').write_text(code+"""
static SKIP:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static COUNT:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
fn g2_visit(i:u32,_:&str,_:&[u32]){
    assert_eq!(COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed),i);
}
fn exercise(){
"""+'\n'.join(calls)+"""
}
fn main(){
    use std::sync::atomic::Ordering::Relaxed;
    exercise();
    let expected="""+str(len(names))+"""u32;
    let check=|| COUNT.swap(0,Relaxed)==expected;
    assert!(check());
    SKIP.store(true,Relaxed);
    exercise();
    assert!(!check(),"check accepted a bypassed native library");
    println!("{expected}");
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
    for line in (log+'\nG2_TIMINGS\n'+timing).splitlines():
        if line=='G2_TIMINGS': group='2d'
        if 'Running unittests' in line:
            group='2d' if 'exact_game_2d' in line else 'tiles'
        if 'Running ' in line and '.rs (' in line:
            path=line.split(' (')[0].split()[-1]
            exe=Path(line.split(' (')[-1][:-1]).name
        if re.match(r'^test .* \.\.\. ok$',line):
            test=line.split()[1]
            names=visited.get((exe,test),set())
            counts[group+'_cases']+=1
            counts[group+'_visits']+=bool(names)
            rows.append('\t'.join([group,path,test,','.join(sorted(names)) or '-']))
            if (exe,test) in first:
                inputs.append((group,path,test,first[exe,test]))
    assert counts['2d_visits'] and counts['tiles_visits'] and inputs,counts
    (work/'visits.tsv').write_text('\n'.join(sorted(rows[1:]))+'\n')
    (work/'payloads').write_text(''.join(row[-1]+'\n' for row in sorted(inputs)))
    counts['payload_cases']=len(inputs)
    return counts

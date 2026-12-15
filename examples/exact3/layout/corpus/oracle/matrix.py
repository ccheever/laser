"""Observe the original loop nests, then route the same templates through K.

Each entry names a starting line and one type per consecutive loop. A dash
is an ordinal into a Rust-only typed choice (e.g. a Property). Numeric and
boolean coordinates carry actual values. No Rust source is read for K replay.
"""
from group import *
from collections import defaultdict
import re


def header(lines,i):
    match=re.match(r'(\s*)for (.*?) in (.*)',lines[i])
    assert match,(i+1,lines[i])
    indent,pat,seq=match.groups()
    while not seq.endswith(' {'):
        i+=1
        seq+='\n'+lines[i]
    end=lines.index(indent+'}',i+1)
    return pat,seq[:-2],i,end


def transform(group,source,plans,record=False,bypass=False):
    lines=source.splitlines()
    original=lines.copy()
    for name,start,types in plans:
        observe=[]
        change=[]
        width=0
        i=start-1
        for j,ty in enumerate(types.split()):
            pat,seq,last,end=header(original,i)
            if j==0:
                outer=end
            elif end!=outer-j:
                raise ValueError(('non-consecutive loops',group,name,i,end,outer))
            if ty=='-':
                value=f'lc_slot{j}'
                observe.append(value+' as i32')
                change.append(f'let {pat}=({seq}).into_iter().nth(lc_params[{width}] as usize).unwrap();')
                width+=1
            else:
                value='_'
                names=pat.strip('()').split(',')
                assert len(names)==len(ty.split(',')),pat
                for var,t in zip(names,ty.split(',')):
                    observe.append(var.strip()+' as i32')
                    cast='!=0' if t=='bool' else ' as '+t
                    change.append(f'let {var.strip()}=lc_params[{width}]{cast};')
                    width+=1
            if record:
                lines[i]=f'for ({value},{pat}) in ({seq}).into_iter().enumerate() {{'
                for k in range(i+1,last+1): lines[k]=''
            else:
                for k in range(i,last+1): lines[k]=''
                if j: lines[end]=''
            i=last+1
        if record:
            lines[start-1]='let mut lc_index=0u32;\n'+lines[start-1]
            lines[last]+=f'\nprintln!("{{}}",serde_json::json!(["{name}",lc_index,[{",".join(observe)}]]));lc_index+=1;'
        else:
            guard='if crate::skip("'+name+'") {return None;}'  if bypass else ''
            lines[start-1]=f'''for lc_params in (0u32..).map_while(|index|{{
                {guard}
                let mut row=[0i32;{width}];
                crate::lc::lc_{group}_{name}(index,&mut row).unwrap().then_some(row)
            }}){{
            '''+'\n'.join(change)
    return '\n'.join(lines)+'\n'


def install_group(src,original,group,plan,custom):
    for module,(functions,plans) in plan.items():
        path=Path('controls',module+'.rs')
        source=transform(group,(original/path).read_text(),plans)
        (src/path).write_text(custom(module,source,False,False))


def probes(group,plan,custom,native_run=False):
    mods={}
    calls=[]
    tests=[]
    for module,(functions,plans) in plan.items():
        path='controls/'+module+'.rs'
        old=(SRC/path).read_text()
        s=transform(group,old,plans,not native_run,native_run)
        s=custom(module,s,not native_run,native_run)
        body=''
        for label in functions.split():
            f=label.rstrip('?')
            arguments=('false','true') if label.endswith('?') else ('',)
            if native_run:
                at=old.index('fn '+f+'(')
                end=old.index('\n}',at)+2
                s+='\n'+old[at:end].replace('fn '+f+'(', 'fn reference_'+f+'(',1)+'\n'
            for arg in arguments:
                if native_run:
                    body+=f"""let expected=reference_{f}({arg});
                    let actual={f}({arg});
                    assert!(expected==actual,"matrix mismatch {module}::{f}");
                    count+=actual.len();\n"""
                else:
                    body+=f'let _={f}({arg});\n'
        s+='\npub(super) fn lc_diff()->usize {let mut count=0usize;\n'+body+'count}\n'
        calls.append('count+='+module+'::lc_diff();')
        if native_run:
            def expose(m):
                if m.string[:m.start()].rstrip().endswith('#[cfg(debug_assertions)]'):
                    return m[0]
                message,func=m.groups()
                call=module+'::'+func+'()'
                tests.append(call+';' if not message else 'crate::must_panic('+module+'::'+func+',"'+message+'");')
                return 'pub(super) fn '+func+'('
            s=re.sub(r'#\[test\]\s+(?:#\[should_panic\(expected = "([^"]+)"\)\]\s+)?fn (\w+)\(',expose,s)
        mods[path]=lambda _,code=s:code
    mods['controls/mod.rs']='pub fn lc_diff()->usize {let mut count=0;\n'+'\n'.join(calls)+'\ncount}\n'+'pub fn lc_offline(){\n'+'\n'.join(tests)+'\n}\n'
    if group in ('flex','replaced') and native_run:
        # The temporary equality assertion compares Control field by field.
        top=mods['controls/mod.rs']
        mods['controls/mod.rs']=lambda s:s.replace('#[derive(Clone, Debug)]\npub struct Control',
            '#[derive(Clone, Debug, PartialEq)]\npub struct Control')+'\n'+top
    return mods,tests


def compare(group,plan,custom,more='',after=''):
    mods,tests=probes(group,plan,custom,True)
    main='mod lc {include!(concat!(env!("LC_LIB"),"/'+group+'.rs"));}\n'+more+'''
fn skip(key:&str)->bool { std::env::args().nth(1).as_deref()==Some(key) }
fn must_panic(f:fn(),msg:&str){
    let err=std::panic::catch_unwind(f).unwrap_err();
    let s=err.downcast_ref::<String>().map(String::as_str)
        .or_else(||err.downcast_ref::<&str>().copied()).unwrap();
    assert!(s.contains(msg));
}
fn main(){
    let n=controls::lc_diff();
    controls::lc_offline();
    '''+after+'''
    println!("matrix compared {n}");
}'''
    exe=compile_oracle(group+'_native',main,mods,[group])
    log=run(exe)
    refused=[]
    for _,plans in plan.values():
        for name,_,_ in plans:
            assert b'matrix mismatch' in run(exe,name,failure=True),name
            refused.append(name)
    return {'templates':int(log.split(b'matrix compared ')[-1]),'offline':tests,'bypass_refused':refused}


def matrix_tests(group,plan,data):
    names=[name for _,plans in plan.values() for name,_,_ in plans]
    table=defaultdict(dict)
    for name,index,row in data:
        assert name in names
        assert table[name].setdefault(index,row)==row
    src=[]
    for name in names:
        rows=table[name]
        count=len(rows)
        width=len(rows[0])
        fn='lc_'+group+'_'+name
        # Bound literal size, include both endpoints and a poisoned short row.
        for start in range(0,count,64):
            n=min(count-start,64)
            expected=words([v for i in range(start,start+n) for v in rows[i]])
            src.append(f'''pub fn test_{fn}_{start}() -> bool:
	facets fuel
	var row: FixedArray[i32, {width}]=fixed_new()
	let expected={expected}
	for j in 0..<{n}:
		if not {fn}(index: {start}+j, edit row: row.as_mut_slice()): return false
		for k in 0..<{width}:
			if row[k]!=as_i32(expected.read_u32_le(4*(j*{width}+k))): return false
	if {fn}(index: {count}, edit row: row.as_mut_slice()): return false
	if {fn}(index: 4294967295, edit row: row.as_mut_slice()): return false
	row[0]=116
	if {fn}(index: 0, edit row: row.as_mut_slice().take_mut({width-1})): return false
	return row[0]==116
''')
    return '\n'.join(src)


def matrix_faults(group,plan):
    faults={}
    code=production(group)
    for _,plans in plan.values():
        for name,_,_ in plans:
            pos=code.index('pub fn lc_'+group+'_'+name+'(')
            cut=code.index(' or row.len',pos)
            before=code[pos:cut]
            faults[name]=(before,before.replace('index>=','index>'))
    return faults

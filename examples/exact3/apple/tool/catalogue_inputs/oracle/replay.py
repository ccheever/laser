import json, itertools
from pathlib import Path

def literal(s):
    return 'b"'+''.join(chr(n) if 32<=n<127 and n not in (34,92) else '\\x%02x'%n for n in (s.encode() if isinstance(s,str) else s))+'"'

def flag(v):
    return str(v).lower()

def spans(parts):
    raw=''.join(parts)
    setup=[f'var ends: FixedArray[u32,{max(1,len(parts))}]=fixed_new()']
    for i,n in enumerate(itertools.accumulate(len(p.encode()) for p in parts)):
        setup.append(f'ends[{i}]={n}')
    return setup,f'data: {literal(raw)},ends: ends.as_slice().take({len(parts)})'

def check_write(call,expected):
    if isinstance(expected,list): expected='\0'.join(expected)
    n=len(expected.encode())
    rows=[f'var dst: FixedArray[u8,{max(1,n)}]=fixed_new()']
    if n:
        rows.extend(['dst[0]=123',f'if {call},edit dst: dst.as_mut_slice().take_mut({n-1}))!=-{n}: return false','if dst[0]!=123: return false'])
    rows.append(f'if {call},edit dst: dst.as_mut_slice())!={n}: return false')
    rows.append(f'return dst.as_slice().eq_at(0,{literal(expected)})')
    return rows

reasons=[None,'compiler wrapper','compiler outside the toolchain or SDK','linker outside the toolchain or SDK','external ICU data directory','external Cargo build directory','response file flags','profile-guided flags']
cfg=['exact_vectors','exact_typography','exact_native','exact_scene_admission','exact_canvas_images','exact_vector_images']

def case(kind,*row):
    call='at_catalogue_'+kind+'('
    if kind=='recipe':
        sim,i,args=row
        return check_write(call+f'simulator: {flag(sim)},index: {i}',args)
    if kind=='target': return check_write(call+'simulator: '+flag(row[0]),row[1])
    if kind=='archive':
        i,t,d,p,args=row
        return check_write(call+f'i: {i},simulator: false,triple: {literal(t)},directory: {literal(d)},package: {literal(p)}',args)
    if kind=='flags':
        name,images,flags,args=row
        bits=sum(1<<cfg.index(f) for f in flags[1::2])
        setup,parts=spans(flags)
        return [f'if {call}name: {literal(name)},images: {flag(images)})!={bits}: return false']+setup+check_write('at_catalogue_rustflags('+parts,args)
    if kind=='env':
        n,v,decl,build,reason=row
        return [f'if at_catalogue_declared({literal(n)})!={flag(decl)}: return false',
                f'if at_catalogue_build_environment({literal(n)})!={flag(build)}: return false',
                f'return at_catalogue_environment(name: {literal(n)},value: {literal(v)},outside: true)=={reasons.index(reason)}']
    if kind=='bypass':
        setup,parts=spans(row[0])
        return setup+[f'return at_catalogue_recipe_bypass({parts})=={reasons.index(row[1])}']
    if kind=='key':
        setup,parts=spans(row[0])
        return setup+check_write(f'at_catalogue_archive_key(common: {literal([1]*32)},sources: {literal([2]*32)},'+parts,row[1])
    if kind=='sources': return check_write(call+'name: '+literal(row[0]),row[1])
    if kind=='output': return check_write(call+'data: '+literal(row[0]),row[1])
    if kind=='command':
        status,program,args,detail,msg=row
        argv=literal('\0'.join(args))
        return check_write(call+f'outcome: {status},program: {literal(program)},args: {argv},detail: {literal(detail)},stdout: b"",stderr: b""',msg)
    if kind=='literal': return check_write(call+'index: '+str(row[0]),row[1])
    if kind=='cargo': return check_write(call+f'present: {flag(row[0] is not None)},jobs: {row[0] or 0}',row[1] or '')
    if kind=='composite':
        bypass,args,key=row
        setup,parts=spans(args)
        return setup+check_write(f'at_catalogue_key(bypass: {flag(bypass)},common: {literal([3]*32)},package: {literal([4]*32)},target: {literal([5]*32)},'+parts,key)
    if kind=='loader':
        paths,kept=row
        absolute=[p if p.startswith('/') else '/work/'+p for p in paths]
        ends=list(itertools.chain.from_iterable(zip(itertools.accumulate(map(len,paths)),itertools.accumulate(map(len,absolute)))))
        keep=[]
        for p in paths:
            used=bool(kept and kept[0]==p)
            keep.append(int(used))
            if used: kept.pop(0)
        assert not kept
        return [f'var keep: FixedArray[u8,{len(paths)}]=fixed_new()',f'var ends: FixedArray[u32,{len(ends)}]=fixed_new()']+[f'ends[{i}]={n}' for i,n in enumerate(ends)]+[
            f'if at_catalogue_loader(paths: {literal("".join(paths))},absolute: {literal("".join(absolute))},ends: ends.as_slice(),defaults: b"/work/target",target: b"/override",dispatcher: b"/work/target",prepared: b"/work/target/hourly/prebuilt-artifacts",parent: b"/work/target/hourly/prebuilt-artifacts/debug/deps",home: b"/home/lib",options: 15,edit keep: keep.as_mut_slice())!={len(paths)}: return false',
            f'return keep.as_slice().eq_at(0,{literal(keep)})']
    raise ValueError(kind)

def cases():
    for i,line in enumerate((Path('oracle/vectors.jsonl').read_text()+Path('oracle/more.jsonl').read_text()).splitlines()):
        row=json.loads(line)
        yield f'pub fn test_ci_{row[0]}_{i}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(case(*row))+'\n'

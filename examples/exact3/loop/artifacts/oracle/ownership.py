"""Exercise each additional stock capture in all three laser test arms."""
import json,struct
from pathlib import Path

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in s)+'"'

def frame(s):
    if isinstance(s,str): s=s.encode()
    return struct.pack('<I',len(s))+s

def reordered(buf,runs):
    # The Rust oracle compares the final map in key order. Put the
    # committed pairs in the order of the K transport for byte replay.
    keys=['CARGO_PKG_'+k for k in ('NAME VERSION DESCRIPTION HOMEPAGE REPOSITORY LICENSE LICENSE_FILE RUST_VERSION README AUTHORS VERSION_MAJOR VERSION_MINOR VERSION_PATCH VERSION_PRE').split()]
    keys+=['CARGO_MANIFEST_DIR','CARGO_MANIFEST_PATH','CARGO_CRATE_NAME']
    i=0
    def read():
        nonlocal i
        n=struct.unpack_from('<I',buf,i)[0]
        i+=4+n
        return buf[i-n:i]
    result=bytearray()
    for _ in range(runs):
        for _ in range(3): result.extend(frame(read()))
        pairs={}
        while True:
            key=read().decode()
            if not key: break
            pairs[key]=read()
        for key in keys:
            if key in pairs: result.extend(frame(key)+frame(pairs.pop(key)))
        assert not pairs
        result.extend(frame(''))
    result.extend(buf[i:])
    return result

def array(key,values,width=64):
    return [f'var {key}: FixedArray[u{width},{max(1,len(values))}]=fixed_new()']+[f'{key}[{i}]={v}' for i,v in enumerate(values) if int(v)]

def flag(x):
    return 'true' if x else 'false'

def case(key,row):
    if key=='environment':
        src,words,groups,private,want=row
        keys="TRACE_SIMCTL GUARD_ROOT SHARED_TARGET".split()
        ordered=['EXACT_HOURLY_'+k for k in keys]+['EXACT_TEST_BOOTED_SIMULATOR','EXACT_HOURLY_CHILD_GROUPS']
        target=int(words[5])!=2**64-1
        targets=['CARGO_TARGET_DIR','EXACT_HOURLY_PRIVATE_TARGET']
        if not target: ordered+=targets
        ordered+=['EXACT_HOURLY_'+k for k in "NATIVE_CACHE DEVICE_RECIPE CARRIER_CACHE SHARED_BUILD_DIRECTORY PREBUILT PUBLISHES SIMULATOR SWIFT_CACHE PRODUCTS SHARED_PRODUCTS".split()]
        ordered+=['EXACT_TEST_TOOLS']
        if target: ordered+=targets
        ordered+=['RUST_TEST_THREADS','PATH','CARGO','EXACT_HOURLY_BUILD_DECLARED']
        unset=bytes([255]*4)
        raw=bytearray()
        key_shared=want['EXACT_HOURLY_SHARED_TARGET']
        for k in ordered:
            if k not in want: continue
            v=want.pop(k)
            if k in ('EXACT_HOURLY_TRACE_SIMCTL','EXACT_HOURLY_SHARED_TARGET','EXACT_TEST_TOOLS') and v is not None:
                if k!='EXACT_HOURLY_SHARED_TARGET': raw.extend(frame(k)+unset)
                else:
                    # Remove the inherited value before setting a replacement.
                    raw.extend(frame(k)+unset)
                    continue
            raw.extend(frame(k)+(unset if v is None else frame(bytes(v))))
            if k=='EXACT_HOURLY_CHILD_GROUPS' or (groups and k=='EXACT_TEST_BOOTED_SIMULATOR'):
                if key_shared is not None: raw.extend(frame('EXACT_HOURLY_SHARED_TARGET')+frame(bytes(key_shared)))
        assert not want
        return array('fields',words)+['var dst: FixedArray[u8,2048]=fixed_new()',
            f'if lo_artifacts_environment(text: {literal(src)},w: fields.as_slice(),groups: {flag(groups)},private_target: {flag(private)},edit dst: dst.as_mut_slice())!={len(raw)}: return false',
            f'if not dst.as_slice().eq_at(0,{literal(raw)}): return false']
    if key=='paths':
        code,hits,expected=row
        lines=array('pairs',hits)+array('kept',[0]*max(1,len(hits)//2))
        lines.append(f'let code={literal(code)}')
        lines.append(f'if lo_artifacts_paths(code:,hits: pairs.as_slice().take({len(hits)}),edit kept: kept.as_mut_slice())!={len(expected)}: return false')
        for j,s in enumerate(expected):
            lines.append(f'if not lo_artifacts_is(data: code,span: kept[{j}],word: {literal(s)}): return false')
        return lines
    if key=='verdict':
        _,line,(log,blocking,success,known,passed,code,after)=row
        raw=bytearray()
        for manifest,path,name,kind in known:
            k=['','lib','bin','example','test','bench'][kind or 0]
            raw.extend(frame(manifest)+frame('')+struct.pack('<I',1)+frame(path)+frame(name)+struct.pack('<BI',1,1)+frame(k))
        lines=array('published',[int(success),0,0xffffffff if code is None else 0,27,23,29])
        lines+=array('idx',[0]*max(1,10*len(known)))
        suffix=after[len(log):]
        lines+=['var msg: FixedArray[u8,256]=fixed_new()','var data: FixedArray[u8,1024]=fixed_new()','var rows: FixedArray[u64,256]=fixed_new()',
            f'let n=lo_artifacts_publish(line: {literal(line)},log: {literal(log)},raw: {literal(raw)},blocking: {flag(blocking)},edit output: published.as_mut_slice(),edit suffix: msg.as_mut_slice(),edit data: data.as_mut_slice(),edit rows: rows.as_mut_slice(),edit targets: idx.as_mut_slice())',
            f'if n!={len(suffix.encode())} or not msg.as_slice().eq_at(0,{literal(suffix)}): return false',
            f'if published[0]!={int(passed)} or published[2]!={0xffffffff if code is None else code} or published[3]!=27 or published[4]!=23 or published[5]!=29: return false']
        return lines
    if key=='products':
        source,all_members,value,error,doc,events,run,only,code,stats,gold=row
        lines=['var data: FixedArray[u8,2048]=fixed_new()','var text: FixedArray[u8,2048]=fixed_new()','var dst: FixedArray[u8,2048]=fixed_new()','var layout: FixedArray[u32,3]=fixed_new()',
               f'let input={literal(source)}',
               f'let v=lo_artifacts_metadata(doc: input,named: b"",excluded: b"",workspace: {flag(all_members)},edit data: data.as_mut_slice())',
               f'if v!={value}: return false']
        if error:
            lines.extend([f'if lo_artifacts_diagnostic(doc: input,error: v,edit dst: dst.as_mut_slice())!={len(error.encode())}: return false',
                          f'if not dst.as_slice().eq_at(0,{literal(error)}): return false'])
        lines.append(f'if lo_artifacts_products(doc: {literal(doc)},log: {literal(events)},run: {flag(run)},only: {flag(only)},edit text: text.as_mut_slice(),edit data: data.as_mut_slice(),edit dst: dst.as_mut_slice(),edit result: layout.as_mut_slice())!={code}: return false')
        if not code:
            expected=reordered(bytes(gold),stats[0])
            for j,n in enumerate(stats): lines.append(f'if layout[{j}]!={n}: return false')
            lines.append(f'if not dst.as_slice().eq_at(0,{literal(expected)}): return false')
        return lines
    src,words,names,paths,roots,expected=row
    lines=array('catalog',words)+array('projects',roots)
    lines+=['var data: FixedArray[u8,1024]=fixed_new()','var rows: FixedArray[u64,512]=fixed_new()','var dst: FixedArray[u8,1024]=fixed_new()','var names: FixedArray[u64,6]=fixed_new()','var table: FixedArray[u32,9]=fixed_new()',
            f'let n=lo_artifacts_candidates(text: {literal(src)},catalog: catalog.as_slice(),edit data: data.as_mut_slice(),edit words: rows.as_mut_slice(),edit dst: dst.as_mut_slice(),edit names: names.as_mut_slice(),edit result: table.as_mut_slice())',
            f'if n!={len(names)}: return false']
    for i,s in enumerate(names): lines.append(f'if not lo_artifacts_is(data: dst.as_slice(),span: names[{i}],word: {literal(s)}): return false')
    lines.append(f'if not lo_artifacts_assign(text: {literal(paths)},projects: projects.as_slice(),edit table: table.as_mut_slice()): return false')
    for i,(a,b,m) in enumerate(expected):
        lines.append(f'if (table[{3*i+2}]&1)!={int(m)}: return false')
        for j,s in enumerate([a,b]):
            k=3*i+j
            if s is None: lines.append(f'if table[{k}]!=0xffffffff: return false')
            else: lines.append(f'if not lo_artifacts_is(data: {literal(paths)},span: projects[table[{k}]],word: {literal(s)}): return false')
    return lines

def replay(work,module,laser,run):
    counts={}
    tests=[]
    for key in ['products','verdict','paths','catalog','environment']:
        vectors=Path('oracle',key+'.jsonl').read_text().splitlines()
        for i,row in enumerate(vectors):
            lines=case(key,json.loads(row))
            tests.append(f'fn test_lo_artifacts_{key}_row_{i}() -> bool:\n\t'+'\n\t'.join(lines+['return true'])+'\n')
        counts[key]=len(vectors)
    name='ownership.lsrk'
    (work/name).write_text(module.read_text()+'\n'+'\n'.join(tests))
    p=json.loads(run([laser,'test',name,'--json','--native-timeout-ms','3600000']))
    assert p['ok'] and not p['entry_errors'] and len(p['arms'])==3
    assert [(Path(e['path']).name,e['status']) for e in p['entries']]==[(name,'complete')]
    assert p['passed']==sum(counts.values()) and all(t['status']=='passed' for t in p['entries'][0]['tests'])
    return dict(command='laser test ownership.lsrk --json --native-timeout-ms 3600000',vectors=counts,passed=p['passed'],arms=len(p['arms']))

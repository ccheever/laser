from pathlib import Path
import os, json, subprocess
import source, fixtures, native

def program():
    return source.private(source.portable())+source.join('jni/bridge')

def build(out,laser,run):
    path=out/'jni_owner.lsrk'
    path.write_text(program())
    run(laser,'build',path,'--owner','TaJni','--release','--lean','--emit-abi',out,'--static-lib',out/'libjni_owner.a')
    v=json.loads(run(laser,'verify',path,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    a,t=v['lean_approved_sites'],v['lean_total_sites']
    return dict(approved=a,residual=t-a)

def compile_test(tree,out,run,flags,compare=False):
    path=out/'jni_test.rs'
    path.write_text('#![allow(unsafe_op_in_unsafe_fn)]\n#[path='+json.dumps(str(tree/'text/android/src/jni.rs'))+'] mod original;\n'+Path('oracle/jni.rs').read_text())
    exe=out/('jni_compare' if compare else 'jni_stock')
    run(*flags,path,*(['--cfg','compare'] if compare else []),'-o',exe)
    return exe

def harvest(tree,out,run,flags,save=False):
    data=run(compile_test(tree,out,run,flags))
    p=Path('oracle/jni.jsonl')
    if save: (out/p.name).write_text(data)
    assert p.read_text()==data
    return len(data.splitlines())

def streams():
    def u(x): return x.to_bytes(4,'little')
    def words(xs,n=4): return b''.join(x.to_bytes(n,'little') for x in xs)
    for line in Path('oracle/jni.jsonl').read_text().splitlines():
        wire,raw,ops=json.loads(line)
        data=bytearray()
        for args,t,f,l,expected,*events in ops:
            data+=u(args[0])+words(args[1:],8)+words(map(len,[t,f,l]))+bytes(t+f+l)
            w=r=0
            for slot,_,_,*params in events:
                if slot==200: w=params[1]
                if slot in (203,205): r=params[1]
            data+=u(w)+bytes(wire[:w])+u(r)+words(raw[:r])+u(len(events))
            for slot,answer,code,*params in events:
                data+=u(slot)+words([answer],8)+u(code)+u(len(params))+words(params,8)
            data+=u(len(expected))+words(expected)
        yield data

def replay():
    code=program()+source.join('oracle/jni_replay')
    for i,data in enumerate(streams()):
        code+=f'\npub fn test_ta_jni_{i}() -> u32:\n\treturn ta_jni_trace({fixtures.literal(data)})\n'
    return code

# Bypass each public operation and each distinct K call site. A skip must
# differ at the stock comparison, even when it can return a well-formed DTO.
SKIPS={
    'new':('let mut s = Session::new','return None;'),
    'drop':('unsafe {\n            drive(self.0.get_mut(), 4','return;'),
    'version':('let mut dst = [0; 24];','return String::new();'),
    'shape':('let (wire, data) = self.run(','return HostShapedRun::default();'),
    'metrics':('let (_, d) = self.run(\n            2,','return FontMetrics{ascent:0.,descent:0.,line_gap:0.,x_height:0.,alphabetic_baseline:0.,ideographic_baseline:0.,hanging_baseline:0.};'),
    'words':('let (_, d) = self.run(3','return None;'),
    'finish':('let n = s\n            .finish','return (out.wire,vec![0;7]);'),
    'read':('assert!(s.read','return (out.wire,data);'),
    'turn':('let slot = s.turn','return Output{ok:0,wire,raw};'),
    'method':('let off = s.method','return Output{ok:0,wire,raw};'),
    'units':('let n = s.units','return Output{ok:0,wire,raw};'),
}

def skip_calls(path):
    code=path.read_text()
    for name,(needle,early) in SKIPS.items():
        assert code.count(needle)==1,name
        code=code.replace(needle,'if std::env::var("TA_SKIP").as_deref()==Ok("jni_'+name+'"){'+early+'}\n        '+needle)
    path.write_text(code)

def comparison(tree,out,run,flags,count):
    n=harvest(tree,out,run,flags)
    exe=compile_test(tree,out,run,native.compile_adapter(tree,out,run,flags),True)
    generated,events=map(int,run(exe,str(count)).split())
    assert generated==count and events>generated
    fault=compile_test(tree,out,run,native.compile_adapter(tree,out,run,flags,skip=skip_calls),True)
    assert run(fault)==Path('oracle/jni.jsonl').read_text()
    refused=[]
    for name in SKIPS:
        r=subprocess.run([fault,'1'],cwd=out,capture_output=True,text=True,env=dict(os.environ,TA_SKIP='jni_'+name))
        assert r.returncode!=0 and 'case 0:' in r.stderr,(name,r.stderr[:400])
        refused.append(name)
    return dict(vectors=n,generated_sessions=generated,table_calls_including_vectors=events,
                bypasses_refused=refused,platform='host JNI tables, no ART')

def mutations(out,laser):
    # Never execute changed request slots against a native function table.
    # Replay against checked K vectors, and require a runtime test failure.
    controls=[
        ('JNI method name','b"shapeRun','b"shapeSun'),
        ('JNI version','q[1]=0x10006','q[1]=0x10005'),
        ('provider sign','dst[n]=45','dst[n]=43'),
        ('surrogate pair','c>=65536','c>65536'),
        ('shape length','q[5]=v[1]&','q[5]=v[0]&'),
        ('metric scale','factor: 0x3f51eb85','factor: 0x3f51eb86'),
        ('descent sign','d^0x80000000','d^0x00000000'),
        ('negative boundary','raw[i]<0x80000000','raw[i]<=0x80000000'),
        ('array minimum','if len>=4:', 'if len>4:'),
        ('global release','return 22\n','return 23\n'),
        ('exception clear','return 17\n','return 23\n'),
    ]
    path=out/'jni_mut.lsrk'
    code=replay()
    rejected=[]
    for label,old,new in controls:
        assert code.count(old)==1,(label,code.count(old))
        path.write_text(code.replace(old,new))
        proc=subprocess.run([laser,'test',path,'--pilot-fuel','200000000','--json'],cwd=out,capture_output=True,text=True)
        report=json.loads(proc.stdout)
        assert proc.returncode==1 and report['failed']>0 and not report['entry_errors'],(label,proc.stderr[:300])
        rejected.append(label)
    return rejected

def sweep():
    import csv
    with Path('oracle/mutations/jni.tsv').open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows
    lines=Path('jni/bridge.lsrk').read_text().splitlines()
    for r in rows:
        assert r['file']=='jni/bridge.lsrk' and r['result']=='refused'
        assert lines[int(r['line'])-1].strip()==r['source']
    return dict(seeded=len(rows),refused=len(rows),additional=0,equivalent=0)

def bench(tree,out,run,flags):
    src=out/'jni_bench.rs'
    shared=Path('oracle/bench.rs').read_text().split('fn sample(')[0]
    cases=Path('oracle/jni.rs').read_text().split('fn main()')[0]
    src.write_text('#![allow(unsafe_op_in_unsafe_fn)]\n#[path='+json.dumps(str(tree/'text/android/src/jni.rs'))+'] mod original;\n'+
                   shared.replace('use exact_layout::Glyph;','')+cases+Path('oracle/jni_bench.rs').read_text())
    run(*flags,src,'--cfg','compare','-o','jni_bench')
    return run(out/'jni_bench')

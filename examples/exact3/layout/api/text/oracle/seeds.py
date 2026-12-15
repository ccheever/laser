"""Compile one renamed call path for each mutation. Require an actual test failure."""
import re
import subprocess

SEEDS=[
    ("width: line.used","width: line.height","bounds_0"),
    ("hash*%0x100000001b3","hash*%3","shape_57"),
    ("family)&7","family)&3","shape_4"),
    ("bits|65536","bits|32768","shape_1"),
    ("font.index<0xfffe0000","font.index<=0xfffe0000","shape_16"),
    ("font.index>=LA_FONT_INSTANCE_GENERIC_BASE","font.index>LA_FONT_INSTANCE_GENERIC_BASE","shape_20"),
    ("size>0x80000000","size>=0x80000000","shape_158"),
    ("&192)!=128","&192)==128","shape_121"),
    ("req.font.size_bits==font.size_bits","true","shape_127"),
    ("and c>previous.id","and c<previous.id","shape_194"),
    ("and c<previous.id","and c>previous.id","shape_123"),
    ("la_text_finite(glyph.advance)","true","shape_129"),
    ("la_text_finite(glyph.x_offset)","true","shape_131"),
    ("la_text_finite(glyph.y_offset)","true","shape_133"),
    ("as_u64(c)>=end","as_u64(c)>end","shape_210"),
    ("i=n-1-j","i=j","shape_193"),
    ("flags[n+i]=0","flags[n+i]=1","shape_122"),
    ("high: f32=0.8","high: f32=0.7","shape_29"),
    ("present: n!=0","present: true","shape_26"),
    ("a: a.metric_revision, b: b.metric_revision","a: b.metric_revision, b: a.metric_revision","shape_116"),
    ("let unique=slots[id]==1","let unique=true","detach"),
    ("slots[id]=slots[id]-1","slots[id]=slots[id]","detach"),
    ("batch.posting=not ready","batch.posting=ready","batch"),
    ("dst[0]=6","dst[0]=5","hash_0"),
    ("x: data[at+10]","x: 0","hash_1"),
    ("at: k+1, plane:)","at: k, plane:)","hash_2"),
    ("at: k+3, plane:)","at: k+2, plane:)","hash_0"),
    ("and state.rest==0","","hash_8"),
    ("x: state.lines","x: 0","hash_0"),
    ("left: u32=256","left: u32=255","cross_arena"),
    ("units: 1): return pending","units: 0): return pending","poll_0"),
    ("job.arena==arena","true","cross_arena"),
    ("job.candidate+1","job.candidate+2","collision"),
    ("store[at+offset+i]!=store[job.other+offset+i]","false","collision"),
    ("store[p+3]+%1","store[p+3]+%2","poll_0"),
    ("if store[p+5]!=0:","if false:","table"),
    ("tree[0]=id+1","tree[0]=id+2","table"),
    ("if store[p+6]!=0:","if false:","poll_22"),
    ("store[p+2]<=8","store[p+2]<8","poll_21"),
    ("table.kind==kind","true","cache"),
    ("slot.present=false","slot.present=true","cache"),
    ("tree.len-p<6","tree.len-p<7","capacity"),
    ("if c==10: escape=110","if c==10: escape=109","shape_467"),
    ("return (lo&1)!=0","return false","shape_437"),
    ("window: 0xffffffffffffffff","window: 4096","defaults"),
    ("if not d.valid: return","if false: return","refusal"),
    ("if not la_text_range(store:, p: LaSpan(start: 0, count: store.len), r: target)","if false","refusal"),
    ("if not job.bound:","if job.bound:","cross_arena"),
    ("if p.id>=slots.len or slots[p.id]==0: return false","if true: return false","detach"),
    ("if batch.posting or batch.requests.start>capacity","if batch.requests.start>capacity","batch"),
]
def mutate(source,suite,laser,out,selected):
    pattern=r'(?m)^(?:pub )?fn (\w+)\(.*(?:\n\t.*)*'
    funcs={m[1]:m[0] for m in re.finditer(pattern,source+suite)}
    copies=[]
    seeds=[]
    for i,(before,after,what) in enumerate(SEEDS):
        test="test_la_text_"+selected.get(what,what)
        assert test in funcs, test
        changed={name for name,body in funcs.items() if before in body and name.startswith("la_")}
        assert changed,before
        from functools import cache
        @cache
        def visit(f):
            body=funcs[f]
            callees=set(re.findall(r'\b(la_\w+)\(',body))-{f}
            if any([visit(c) for c in callees]):
                changed.add(f)
            return f in changed
        assert visit(test),before
        names={k:f"la_seed_{i}_{k}" for k in changed}
        names[test]=f"test_la_seed_{i}_refused"
        for k in sorted(changed):
            body=funcs[k].replace(before,after)
            copies.append(re.sub(r'\b\w+\b',lambda m:names.get(m[0],m[0]),body))
        seeds.append(dict(replace=before,by=after,witness=test))
    path=out/"mutation.lsrk"
    path.write_text(source+suite.split("pub fn test_la_text_shape_")[0].replace('pub fn test_', 'fn test_')+"\n"+"\n".join(copies)+"\n")
    proc=subprocess.run([laser,"test",path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (out/"mutation.log").write_text(proc.stdout)
    killed=re.findall(r'FAIL test_la_seed_(\d+)_refused: pilot=Ok\(0\)',proc.stdout)
    missing=set(range(len(seeds)))-set(map(int,killed))
    if not proc.returncode or missing:
        print(proc.stdout[-1000:])
        raise RuntimeError([seeds[i] for i in sorted(missing)])
    return seeds

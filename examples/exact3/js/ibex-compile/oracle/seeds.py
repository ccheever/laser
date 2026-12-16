from mutate import run_replay
from cases import cases
from join import join
import re

# Keep failures independent. A normal return of 1 from the C probe means
# at least one replay disagreed. A compile error is not a killed seed.
def mutations():
    src=join()
    trials=[
        ('prelude','b"window"','b"windox"'),
        ('clause','b"export {"','b"Export {"'),
        ('local','if result!=0: return result','if result!=0: return 0'),
        ('range','text:JIC_MISSING','text:JIC_INVALID'),
        ('suffix','b".mts"','b".cts"'),
        ('namespace','opts[1]=1','opts[1]=0'),
        ('budget','JIC_PACKAGE_MAX_FUNCTIONS: u32=65536','JIC_PACKAGE_MAX_FUNCTIONS: u32=65535'),
        ('resolver','names.eq_at(p,spec)','not names.eq_at(p,spec)'),
        ('debug','b"no module "','b"no modula "'),
        ('short_entry','if n>as_u64(tmp.len): return 5','if n>=as_u64(tmp.len): return 5'),
        ('overrun_entry','if n>as_u64(tmp.len): return 5','if false: return 5'),
        ('diagnostic','b"ibex-compile failed for "','b"ibex-compile failed For "'),
        ('format','format:2,bytes:PlanBytes','format:1,bytes:PlanBytes'),
        ('integer','dst[pos]=113','dst[pos]=112'),
        ('atom','dst[script+16]=as_u8(atom)','dst[script+16]=as_u8(10)'),
        ('packed','x:cursor-start','x:cursor-start+1'),
        ('factor','body[used]=as_u8(as_u32(s[p])-48)','body[used]=as_u8(as_u32(s[p])-49)'),
        ('sum','ops[18]=as_u8(factor)','ops[18]=as_u8(factor-1)'),
        ('capture','body[9]=as_u8(inc)','body[9]=as_u8(inc-1)'),
        ('shape','x:0x0d01','x:0x0c01'),
        ('metadata','x:0x90002','x:0x90003'),
    ]
    # Duplicate only the changed function and its callers under private
    # names. The combined entry requires a mismatch for *each* seed.
    text=src+'\n'+cases()
    split=re.compile(r'(?m)(?=^(?:pub )?fn )')
    funcs={}
    for item in split.split(text):
        m=re.match(r'(?:pub )?fn (\w+)\(',item)
        if m:
            body=re.split(r'\n(?=[^ \t\n])',item,1)[0]
            funcs[m[1]]=body.replace('pub fn ','fn ',1)
    targets = "check_0 admit_15 admit_31 bundle_78 module_87 module_83 limit_13 graph_116 missing_113 jic_miss_capacity jic_miss_capacity module_88 module_83 module_90 module_86 module_83 module_118 module_132 module_128 module_125 module_83".split()
    assert len(trials)==len(targets)
    extra=[]
    for idx,(label,old,new) in enumerate(trials):
        if label=='budget':
            # The constant is shared by the public getter and graph option.
            old='return JIC_PACKAGE_MAX_FUNCTIONS'
            new='return JIC_PACKAGE_MAX_FUNCTIONS-1'
        changed=[k for k,v in funcs.items() if old in v and k.startswith('jic_')]
        assert len(changed)==1,(label,changed)
        names=set(changed)
        target='test_'+targets[idx]
        for _ in range(len(funcs)):
            before=len(names)
            for k,v in funcs.items():
                if (k.startswith('jic_') or k==target) and any(re.search(r'\b'+n+r'\(',v) for n in names):
                    names.add(k)
            if before==len(names):break
        tests=sorted(n for n in names if n.startswith('test_'))
        assert tests,label
        prefix=f'jic_seed{idx}_'
        # Duplicate the target with its original case parameters.
        if label=='overrun_entry':
            assert run_replay(text.replace('if n>as_u64(tmp.len): return 5','if false: return 5',1))==2
            continue
        for k,v in funcs.items():
            if k in names:
                body=v.replace(old,new,1) if k in changed else v
                extra.append(re.sub(r'\b('+'|'.join(names)+r')\(',lambda m:prefix+m.group(0),body))
        calls='\n'.join('  if not '+prefix+t+'(): return true' for t in tests)
        extra.append(f'fn test_seed_{label}() -> bool:\n  facets no_gc, fuel\n{calls}\n  return false')
    assert run_replay(text+'\n'+'\n'.join(extra))==0
    return [label for label,_,_ in trials]

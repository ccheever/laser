"""Compile independent faults together by copying their K callers under distinct names."""
from join import read
import re

edits = [
    ('font_axes','if not s.eq_at(at,b"fvar"): continue','if not s.eq_at(at,b"fvar"): break'),
    ('bundled','if size==0:', 'if size!=0:'),
    ('targets','event>=16','false'),
    ('images','kind==1 or kind==2','kind==1'),
    ('sounds','size>=s.len-body','size>s.len-body'),
    ('sounds','wav[0]>wav[1]*10','wav[0]>=wav[1]*10'),
    ('families','svg_ci(s: trimmed,t: b"unset")','false'),
    ('icon_svg','svg_eq(s: tag,t: b"title")','false'),
    ("publication","if total==0: return 0","if total==0: return 1"),
    ('font_axes','low>high','low>=high'),
    ('font_axes','if pairs.len<4','if pairs.len<3'),
    ('font_axes','size<=s.len-start','size<s.len-start'),
    ('images','b"loading"','b"loadinG"'),
    ('color_profile','b"saturation"','b"Saturation"'),
    ('bundled','b"GIF89a"','b"GIF89b"'),
    ('sounds','rate>96000','rate>=96000'),
    ('icon_svg','if mixed:', 'if not mixed:'),
    ('svg_notes','if id==12:', 'if id==22:'),
    ('svg_property','if rule: return svg_ci','if not rule: return svg_ci'),
    ('confined','suffix.len<6','suffix.len<16'),
    ('fonts','if overlaps: continue','if not overlaps: continue'),
    ('families','b"-apple-system"','b"Xapple-system"'),
    ('targets','if svg!=0 and not svg_eq(s: name,t: b"watchos")','if svg!=0'),
    ('roles','c==46 or c==95','c==46'),
    ('icons','b"icon|"','b"icon!"'),
]

def copies(source,tests):
    # Only include functions. All unmodified callees and types refer to the
    # clean production module. Never change a test input or expected result.
    code=source+tests
    blocks=re.split(r'(?m)^(?=(?:pub )?(?:fn|const|record|sum|owner) |@)',code)
    functions={}
    for block in blocks:
        m=re.match(r'(?:pub )?fn (\w+)\(',block)
        if m: functions[m[1]]=block
    calls={k:set(re.findall(r'\b(\w+)\(',b)) for k,b in functions.items()}
    for i,(module,before,after) in enumerate(edits):
        part=read(module+'.lsrk')
        assert part.count(before)==1,before
        owners=[k for k,v in functions.items() if before in v and ('fn '+k+'(') in part]
        assert len(owners)==1,owners
        changed=set(owners)
        while True:
            new={k for k,refs in calls.items() if refs & changed} - changed
            if not new: break
            changed.update(new)
        assert any(k.startswith('test_cl_') for k in changed),module
        rename=re.compile(r'\b('+'|'.join(sorted(changed))+r')(?=\()')
        for name,block in functions.items():
            if name not in changed: continue
            if name==owners[0]: block=block.replace(before,after)
            yield rename.sub(r'\1_fault_'+str(i),block)

def reject(source,tests,laser,work,run):
    (work/'mut.lsrk').write_text(source+tests+'\n'+'\n'.join(copies(source,tests)))
    failure=run(laser,'test','mut.lsrk',log='mutations',fail=True)
    refused=[]
    for i,edit in enumerate(edits):
        hit=re.search(r'FAIL (test_cl_\w+_fault_'+str(i)+r'):',failure)
        assert hit,(edit,failure[-500:])
        refused.append([*edit,hit[1]])
    print(len(refused),'independent edits refused',flush=True)
    return refused

"""Compare the two installed header paths after resolving the same slots."""
from pathlib import Path as P
from run import work, run, rust, engine, source_code, laser
from bench import statistics_for
import hashlib, json, sys
from header_inputs import inputs
src=source_code()
assert (work/'publish.lsrk').read_text()==src
join,flags=inputs(meter=True)
meter=P('oracle/measured.rs').read_text()
meter=meter[meter.index('struct Meter;'):meter.index('fn table(')]
original=(engine/'src/publish.rs').read_text()
start=original.index('let next_covered: alloc::collections::BTreeSet<exact_core::SlotId>')
end=original.index('if let Some(session) = &mut self.session {',start)
original=original[start:end]
adapted=P('oracle/adapter/covered.rs').read_text()
def method(label,text):
    start=text.index('projection')
    end=text.index('node as u32))',start)+len('node as u32))')
    text=text[:start]+'input.iter().copied().flatten()'+text[end:]
    return ('fn '+label+'(&mut self,input:&[Option<SlotId>])->Update {\n'+text+
            '\nSome((leaving,entering))\n} else {None}\n}\n')
join+=meter+'impl Host<Set> {\n'+method('stock',original)+'}\n'
join+='impl Host<state::HeaderStore> {\n'+method('bridge',adapted)+'}\n'
(work/'header_inputs.rs').write_text(join)
path=work/'header_cost.rs'
path.write_bytes(P('oracle/header_cost.rs').read_bytes())
run('rustc','--edition=2021','-O','-Cpanic=abort','-Awarnings',*flags,
    path,'-o',work/'header_cost')
samples={}
for line in run(work/'header_cost').splitlines():
    n,order,*v=line.split()
    case=samples.setdefault(n+' '+order,dict(initial=[],heap=[],times=[]))
    if v[0]=='initial':
        case['initial'].append(list(map(int,v[1:])))
    elif v[0]=='memory':
        case['heap'].append(list(map(int,v[1:])))
    else:
        case['times'].append(list(map(int,v)))
assert len(samples)==9
for name,case in samples.items():
    assert len(case['initial'])==len(case['heap'])==2 and len(case['times'])==16
    case['summary']=statistics_for([' '.join(map(str,r)) for r in case['times']])
    print(name,case['summary'],flush=True)
info=dict(compiler=run(laser,'--version').strip(),rustc=run('rustc','--version').strip(),
          runtime_metered=sys.platform=='darwin',sha256=hashlib.sha256(src.encode()).hexdigest(),samples=samples)
(work/'header-cost.json').write_text(json.dumps(info,indent=2)+'\n')

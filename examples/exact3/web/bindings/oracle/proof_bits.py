"""Compare both K proof entry points with the original accumulation loop."""
import json,os
from pathlib import Path
from stage import work,rust

def verify(run,evidence):
    s=(rust/'web/src/binding-stops.rs').read_text()
    a=s.index('const MAX_STOPS:')
    b=s.index('impl Refusal',a)
    c=s.index('    if !initial.is_finite()')
    d=s.index('\n}',c)
    signature='fn proof_ref(initial:f64,stores:&[u64],sources:&Sources)->Proof {\n'
    (work/'proof_ref.rs').write_text(s[a:b]+signature+s[c:d+2])
    exe=work/'proofbits'
    run('rustc','--edition=2021','-O','oracle/proof_bits.rs','-L',work,'-lstatic=webbindings','-o',exe,
        env=dict(os.environ,BINDINGS=str(work/'webbindings.rs')))
    count,refused=map(int,run(exe).split())
    assert count>=1_000_000 and 0<refused<count
    evidence.update(per_entry=count,refusals=refused,accepted=count-refused,
                    seed='a788d93b52aaacb9',entries=['web_binding_stops_read','web_bindings_stop_next'],
                    parameters=['initializer','left','right'],patterns=['-0','inf','-inf','NaN','subnormal','+0'])
    Path('proof-bits.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(count,refused)

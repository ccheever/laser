"""Compare grammar-generated stimuli directly with the Rust bodies."""
import json, re, os
from runtime import stage, overlay, work, here, link, cargo

def compare(run=None):
    src=stage()
    link(work,overlay)
    helpers=(here/'adapter/projection.rs').read_text()+(here/'record.rs').read_text()
    (src/'group_bridge.rs').write_text('#![allow(dead_code)]\n'+helpers)
    with (src/'lib.rs').open('a') as f:f.write('\n#[cfg(test)] mod group_bridge;\n')
    group=src/'grouped.rs'
    original=group.read_text()
    assert original.count("fn symbol<'a>")==1
    group.write_text(original.replace("fn symbol<'a>","pub(crate) fn symbol<'a>")+
                     '\n#[cfg(test)] mod generated;\n')
    (src/'grouped/generated.rs').write_text((here/'generated.rs').read_text())
    cargo('generated','contract-lower',run,('--lib','grouped::generated::generated_inputs','--','--exact','--nocapture'))
    data=(work/'generated.log').read_text()
    m=re.search(r'generated (\d+) (\[[0-9, ]+\]) invalid (\d+) refused (\d+)',data)
    assert m,data[-1800:]
    seed,counts,bad,refused=m.groups()
    labels=['accessory','wire_look','symbol','section_transition','card_transition','animation','symbol_with_icons']
    totals=json.loads(counts)
    assert len(totals)==len(labels) and min(totals)>=1_000_000
    print(m.group(),flush=True)
    widths=[list(map(int,row)) for row in re.findall(r'width (\d+) (\d+) (\d+) (\d+)',data)]
    assert len(widths)==15
    return dict(widths_op_n_debug_rust_ns_release_k_ns=widths,seed=int(seed),compared=dict(zip(labels,totals)),invalid_wire=int(bad),animation_refusals=int(refused))

if __name__=='__main__':compare()

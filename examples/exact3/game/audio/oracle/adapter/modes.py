# Preserve Rust's const slice interface with the literals used by K at run time.
coefficients = Path('modal.lsrk').read_text()
variants = ['Terracotta','Wood','Stone','Glass','Metal']
tables = [[] for _ in variants]
pattern = r'if material==(\d+) and index==(\d+): return GaMode\(hz: (.*?), decay: (.*?), gain: (.*?)\)'
for group, index, hz, decay, gain in re.findall(pattern,coefficients):
    table = tables[int(group)]
    assert int(index)==len(table)
    table.append('ModalMode{freq_hz:'+hz+',decay_s:'+decay+',gain:'+gain+'}')
assert [len(v) for v in tables]==[4,3,4,4,4]
keys = [i*256+len(t) for i,t in enumerate(tables)]
constants = ','.join(f'Self::{v}=>{key}' for v,key in zip(variants,keys))
arms = [f'{key}=>&[{",".join(modes)}]' for key,modes in zip(keys,tables)]
modal=method(modal,'modes','let view=match self {'+constants+'}; match crate::k::mode_bank(self as u32,view) {'+',\n'.join(arms)+',_=>unreachable!()}')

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
arms = [f'Self::{variant}=>&[{",".join(modes)}]' for variant,modes in zip(variants,tables)]
modal=method(modal,'modes','match self {'+',\n'.join(arms)+'}')

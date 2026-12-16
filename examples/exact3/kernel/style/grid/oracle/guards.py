"""Recheck surviving edits against noncanonical inputs and an actual 16 MiB + 1 loan."""
from pathlib import Path
import csv,runpy
here=Path(__file__).resolve().parent

probe="""
@export_abi
fn ks_grid_guards(text: Slice[u8]) -> bool:
	facets fuel
	var dst: FixedArray[u8,4]=fixed_new()
	var lines: FixedArray[KsGridLine,2]=fixed_new()
	let invalid=ks_grid_pair(a: 1,x: 0,b: 0,y: 0,first: b"",last: b"",edit lines: lines.as_mut_slice())
	if invalid.valid!=0 or ks_grid_root_reader(2): return false
	let field=ks_grid_write_field(mask: as_u64(1)<<37,start: 37,value: 0,text:,edit dst: dst.as_mut_slice())
	return field.status==8 and field.consumed==4 and field.value==text.len and dst.as_slice().read_u32_le(0)==text.len
"""

def check(lead):
    arena=runpy.run_path(str(here/'arena.py'))
    marker='\n// Grid boundary tests.\n'
    source=lead.focus(arena['runner']['code']()+marker,marker,probe)+probe
    def passes(body):
        p=lead.work/'guard.lsrk'
        p.write_text(body)
        wasm=p.with_suffix('.wasm')
        lead.run(lead.laser,'build',p,'--release','--lean','--target=wasm32','-o',wasm,'--json')
        result=lead.run('node',here/'guards.mjs',wasm).strip()
        assert result in ('1','0')
        return result=='1'
    assert passes(source)
    hits=[]
    for r in csv.DictReader((here/'sweeps/rows.tsv').open(),delimiter='\t'):
        if r['result']!='SURVIVED' or r['line'] not in ('76','103','123'): continue
        line=r['source']
        if r['line']=='103' and r['became']=='false': continue
        assert source.count(line)==1 and r['was'] in line
        assert not passes(source.replace(line,line.replace(r['was'],r['became'],1))),r
        hits.append((r['line'],r['was'],r['became']))
    assert len(hits)==4
    return hits

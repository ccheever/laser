"""Exercise one new unit first and replay all raw fixtures on survivors."""
from pathlib import Path
import csv, hashlib, os, re, runpy, subprocess, sys
here=Path(__file__).resolve().parent
sweep=runpy.run_path(str(here/'sweep.py'))
runner=sweep['runner']
from focus import decl,focus

def stage(unit):
    fixture=(here/'extended.lsrk').read_text()
    names={"rows": ["links"], "scan": ["raw_retry","shape","decimal"],
           "snapshot": ["metadata","malformed"]}[unit]
    tests=""
    matches=list(decl.finditer(fixture))
    for i,m in enumerate(matches):
        if m[1] in ["test_ks_grid_"+n for n in names]:
            tests+=fixture[m.start():matches[i+1].start() if i+1<len(matches) else None]+"\n"
    if unit=="scan":
        tests+='''
@export_abi
fn test_ks_grid_scanner_limits() -> bool:
	facets fuel
	var tags: FixedArray[u64,16]=fixed_new()
	var spans: FixedArray[u64,16]=fixed_new()
	var bytes: FixedArray[u8,64]=fixed_new()
	if ks_grid_scan(s: b"other(1fr)",edit tokens: tags.as_mut_slice(),edit spans: spans.as_mut_slice(),edit data: bytes.as_mut_slice())!=0: return false
	if ks_grid_scan(s: b"repeat(2,minmax(fit-content(0),1fr))",edit tokens: tags.as_mut_slice(),edit spans: spans.as_mut_slice(),edit data: bytes.as_mut_slice())!=0: return false
	tags[0]=1
	if ks_grid_tracks_components(events: tags.as_slice().take(1),edit shape: spans.as_mut_slice().take_mut(1))!=1: return false
	tags[0]=12
	return ks_grid_tracks_components(events: tags.as_slice().take(1),edit shape: spans.as_mut_slice())==0
'''
    if unit=="rows":
        tests+='''@export_abi
fn test_ks_grid_all_masks() -> bool:
	facets fuel
	let links=ks_style_grid_link(0)
	for i in 0..<64:
		var after: u32=0
		for j in 0..<6:
			if (i&(1<<j))!=0:
				after=ks_grid_advance(links:,mask: as_u64(i)<<36,after:)
				if after!=j+1 or ks_grid_route(links:,id: 36+j)!=after: return false
		if ks_grid_advance(links:,mask: as_u64(i)<<36,after:)!=0: return false
	for j in 0..<256:
		let a=ks_grid_enum(op: 1,value: j)
		let b=ks_grid_enum(op: 6,value: j)
		if j<5:
			if a!=j+1: return false
		else if a!=0: return false
		if j<30:
			if b!=j+1: return false
		else if b!=0: return false
	return true
'''
    if unit=="snapshot":
        tests+="""
@export_abi
fn test_ks_grid_snapshot_bounds() -> bool:
	facets fuel
	var tags: FixedArray[u64,1]=fixed_new()
	var flags: FixedArray[u32,1]=fixed_new()
	var bytes: FixedArray[u8,16]=fixed_new()
	flags[0]=3
	tags[0]=1
	if ks_grid_tracks_reads_rem(events: tags.as_slice(),flags: flags.as_slice()): return false
	for i in 0..<2:
		tags[0]=as_u64(i*14)
		if ks_grid_tracks_css(events: tags.as_slice(),spans: tags.as_slice(),data: b"",edit dst: bytes.as_mut_slice())!=0: return false
	return true
"""
        tests+=fixture[fixture.index('fn ks_grid_piece'):fixture.index('@export_abi\nfn test_ks_grid_links')]
        for i,row in enumerate((here/'vectors.txt').read_text().splitlines()):
            v=bytes.fromhex(row.split()[1])
            if v[0] not in (8,9):continue
            word=''.join('\\x%02x'%c for c in v)
            tests+=f'''@export_abi
fn test_ks_grid_typed_{i}() -> bool:
	facets fuel
	let v=b"{word}"
	let n=v.read_u32_le(4)
	return ks_grid_constructed(mode: as_u32(v[0]),s: v.tail(48).take(n),t: v.tail(48+n),w: v.tail(16).take(32))
'''
    marker="\n// grid unit control\n"
    return focus(runner['code']()+marker,marker,tests)+tests

def digest(unit):
    h=hashlib.sha256(sweep['digest'](unit).encode())
    h.update(Path(__file__).read_bytes())
    h.update(stage(unit).encode())
    return h.hexdigest()

if __name__=="__main__":
    unit=sys.argv[1]
    if os.environ.get("KMUTATE_ROOT"):
        p=Path(os.environ['KMUTATE_ROOT'])/'unit.lsrk'
        p.write_text(stage(unit))
        os.execv(os.environ["LASER"],[os.environ["LASER"],"test",str(p),"--native-timeout-ms","8000","--json"])
    path=here/'sweeps'/(unit+'.tsv')
    path.parent.mkdir(exist_ok=True)
    value=digest(unit)
    cmd=['kmutate','grid/'+unit+'.lsrk','--root','.','--jobs','2','--max','40','--timeout','45','--out',str(path),
         '--fast','python3 -B grid/oracle/units.py '+unit,'--run','python3 -B grid/oracle/sweep.py '+unit]
    result=subprocess.run(cmd)
    assert digest(unit)==value and result.returncode in (0,1) and path.exists()
    path.with_suffix('.sha256').write_text(value+'\n')

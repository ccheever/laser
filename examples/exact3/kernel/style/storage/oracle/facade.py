"""Probe the facade from the stock crate and replay its answers in K."""
import hashlib
import shutil
from driver import c,here
from focus import decl
from run import literal


def replay():
    dest=c.work/'stock/kernel/style/examples/facade.rs'
    raw=dest.with_name('facade_candidate.inc')
    shutil.copy('oracle/adapter/raw.rs',raw)
    shutil.copy(here/'oracle/facade.rs',dest)
    abi_hash=hashlib.sha256((c.abi/'style.rs').read_bytes()).hexdigest()[:16]
    flags=f'--cfg=ks_binding_{abi_hash} -Ldependency={c.abi} --extern=laser_style={c.abi}/liblaser_style.rlib'
    try:
        log=c.cargo('stock','run','-p','exact-kernel-style','--example','facade',
                    env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags))
    finally:
        dest.unlink()
        raw.unlink()
    rows=bytearray()
    formats=[]
    details=[]
    for line in log.splitlines():
        key,value=line.split(" ",1)
        if key=='detail':
            details.append(value)
        elif key=='time':
            formats.append(value.encode())
        else:
            assert int(key)==len(rows)
            rows.append(int(value))
    assert len(details)==3 and len(rows)==256 and len(formats)==9
    c.stage['refusal_detail_gap']=dict(stock=details,adapter='invalid schema')
    c.stage['facade']=dict(predicates=len(rows)*3,formats=len(formats),
                           sha256=hashlib.sha256(log.encode()).hexdigest())
    # Extract the exact definitions that the combined library linked.
    source=(c.work/'style.lsrk').read_text()
    entries=list(decl.finditer(source))
    selected={'sc_row_box','sc_time_format','sc_has','sc_nth','sc_copy','sc_fits','SC_NONE','SC_SHORT'}
    body=''.join(source[m.start():entries[i+1].start()] for i,m in enumerate(entries)
                 if m[1] in selected)
    assert len(list(decl.finditer(body)))==len(selected)
    tests=f'''
@export_abi
fn test_ks_storage_grouped() -> bool:
	let flags={literal(rows)}
	var words: FixedArray[u64,4]=fixed_new()
	for id in 0..<256:
		words[id/64]=as_u64(1)<<(id%64)
		for j in 0..<3:
			let want=(as_u32(flags[id])&(1<<j))!=0
			if sc_row_box(words: words.as_slice(),column: j>0,subtitle: j==2)!=want: return false
		words[id/64]=0
	return true

@export_abi
fn test_ks_storage_time() -> bool:
	var dst: FixedArray[u8,32]=fixed_new()
'''
    for index,name in enumerate(formats):
        tests+=f'''	if sc_time_format(index: {index},edit dst: dst.as_mut_slice())!={len(name)}: return false
	let expected{index}={literal(name)}
	for i in 0..<{len(name)}:
		if dst[i]!=expected{index}[i]: return false
'''
    tests+=f'''	return sc_time_format(index: {len(formats)},edit dst: dst.as_mut_slice())==SC_NONE
'''
    return body,tests

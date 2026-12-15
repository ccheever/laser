from pathlib import Path

files='vendor/base/002/text vendor/canvas/types vendor/canvas/codes vendor/canvas/list vendor/canvas/geom vendor/gpu/painter/types vendor/gpu/painter/lib vendor/gpu/painter/destination vendor/gpu/painter/path vendor/gpu/painter/stroke vendor/gpu/painter/raster vendor/gpu/painter/blur vendor/turn solid types store records image gradient shapes strokes dashes paint translate collect dash_double errors'
def join(names):
    return '\n'.join(Path(f+'.lsrk').read_text() for f in names.split())

def inks(data):
    tests=''
    for i,line in enumerate(data.splitlines()):
        *vals,op,mode,x,y,z,a=line.split()
        args=','.join(k+': f32_from_bits('+v+')' for k,v in zip('rgba',vals)) + ',global: f32_from_bits('+vals[4]+')'
        tests+=f"""
pub fn test_cp_ink{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32,4]=fixed_new()
	let kind=cp_solid({args},op: {op},edit dst: dst.as_mut_slice())
	return kind=={mode} and dst[0]=={x} and dst[1]=={y} and dst[2]=={z} and dst[3]=={a}
"""
    return tests

def diagnostics():
    from replay import bytes_k
    calls=[]
    for row in Path("oracle/reasons.tsv").read_text().splitlines():
        code,reason=row.split("\t")
        calls.append(f"\tif not cp_reason_is(code: {code},expected: {bytes_k(reason.encode())}): return false\n")
    return ("\npub fn test_cp_reasons() -> bool:\n\tfacets no_gc, fuel\n"+''.join(calls)+"\treturn true\n")

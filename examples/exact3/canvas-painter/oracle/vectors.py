from pathlib import Path

files='tables/debug vendor/base/002/text vendor/canvas/types vendor/canvas/codes vendor/canvas/list vendor/canvas/geom vendor/gpu/painter/types vendor/gpu/painter/lib vendor/gpu/painter/destination vendor/gpu/painter/path vendor/gpu/painter/stroke vendor/gpu/painter/raster vendor/gpu/painter/blur vendor/base/006/libm/fused vendor/base/006/libm/remainder vendor/base/006/libm/roots vendor/base/006/libm/single solid types store records image gradient shapes strokes dashes paint translate collect dash_double errors'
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

def growth():
    import struct
    from replay import bytes_k
    path=[(41,[1,1]),(42,[2,1]),(42,[2,2])]
    rect=[(53,[0,0,3,3])]
    image=[(70,[1,97])]
    cases=[
        [(1,[]),(2,[]),(3,[])],
        path+[(52,[0]),(51,[])],
        image+[(71,[1,0,0,1,1,0,0,3,3])],
        image+[(34,[2,1,0]),(36,[2])]+rect,
        [(55,[0,0,3,5])],
        [(22,[0,0,0,1]),(24,[2,1])]+rect,
        [(72,[0,0,1,1,255])],
        [(30,[1,0,0,1,1]),(32,[1,1,1,2,3,1]),(32,[1,0,0,2,3,1]),(11,[1])]+rect,
    ]
    for i,ops in enumerate(cases):
        data=b'EC2D\x01\0\0\0'
        for op,v in ops:
            data+=struct.pack('<II'+'d'*len(v),op,len(v),*v)
        yield f'\npub fn test_cp_growth{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn cp_probe_growth({bytes_k(data)})\n'

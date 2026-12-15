from pathlib import Path
from replay import literal


def extra_cases():
    for i,row in enumerate(Path("oracle/extra.tsv").read_text().splitlines()):
        mode,source,answer=row.split('\t')
        data=literal(bytes.fromhex(source))
        result=bytes.fromhex(answer)
        kind={'private':'resources','component':'resources','reserved':'resources',
              'release':'build','development':'build'}.get(mode,mode)
        pre=f'pub fn test_mac_{kind}_{i}() -> bool:\n\tfacets fuel\n'
        if kind in ('resources','documents'):
            verb='document' if kind=='documents' else mode
            yield pre+f'\treturn mac_{verb}({data})=={result.decode()}\n'
        else:
            if kind=='admit':
                call=f'mac_guidance(raw:{data}, '
            elif kind=='prebuilt':
                call=f'mac_sha256(data:{data}, '
            else:
                call=f'mac_swift_job(help:{data}, work:b"work dir", cache:b"work dir/swift-cache/cas", release:{str(mode=="release").lower()}, '
            yield pre+f'''	var buf: FixedArray[u8,{max(1,len(result))}]=fixed_new()
	let need={call}edit dst:buf.as_mut_slice().take_mut(0))
	if need!={len(result)}: return false
	let n={call}edit dst:buf.as_mut_slice())
	return n==need and buf.as_slice().eq_at(0,{literal(result)})
'''
            if kind=='prebuilt':
                split=len(bytes.fromhex(source))//2
                yield f'''pub fn test_mac_prebuilt_split_{i}() -> bool:
	facets fuel
	var state: FixedArray[u32,75]=fixed_new()
	var buf: FixedArray[u8,64]=fixed_new()
	let s={data}
	if mac_digest_step(data:s.take({split}),eof:false,edit state:state.as_mut_slice(),edit dst:buf.as_mut_slice())!=1: return false
	if mac_digest_step(data:s.tail({split}),eof:false,edit state:state.as_mut_slice(),edit dst:buf.as_mut_slice())!=1: return false
	if mac_digest_step(data:b"",eof:true,edit state:state.as_mut_slice(),edit dst:buf.as_mut_slice().take_mut(63))!=3: return false
	if mac_digest_step(data:b"",eof:true,edit state:state.as_mut_slice(),edit dst:buf.as_mut_slice())!=2: return false
	if mac_digest_step(data:b"",eof:true,edit state:state.as_mut_slice(),edit dst:buf.as_mut_slice())!=0: return false
	return buf.as_slice().eq_at(0,{literal(result)})
'''

from pathlib import Path
import json,gzip

def data(s):
    return s.encode() if isinstance(s,str) else bytes(s)

esc=['\\x%02x'%i if i<32 or i>=127 or i in (34,92) else chr(i) for i in range(256)]
def literal(s):
    return 'b"'+''.join(esc[i] for i in data(s))+'"'

def flags(names,mask):
    return ', '.join(f"{name}: {str(bool(mask&(1<<i))).lower()}" for i,name in enumerate(names.split()))

def vector(i,row):
    tag,*args,expected=row
    if tag=='launch':
        call='at_launch_hooks('+flags('marks audit transport origin_observation observed_unmarked',args[0])
    elif tag=='raster':
        call='at_emit_row_raster_hooks('+flags('heading typography text_styles images',args[0])
    elif tag=='session':
        call='at_create_app_session(create: '+literal(args[0])+', measure: '+literal(args[1])+', resident: '+str(args[2]).lower()
    elif tag=='args':
        call='at_optional_feature_archive_args(target: '+literal(args[0])+', catalogue: '+literal(args[1])+', piece: '+literal(args[2])+', '+flags('gestures ibex_carrier',args[3])
    elif tag=='header':
        call='at_swift_header(which: '+str(args[0])
    elif tag in ('emit','host','image','list'):
        bits,*parts=args
        loans=', '.join(k+': '+literal(v) for k,v in zip('session viewport owner app auth surface contacts'.split(),parts[:3] if tag in ('list','image') else parts))
        if tag=='list':
            call='at_emit_row_raster_list_links(row_raster: '+str(bool(bits[47])).lower()+', '+loans
        elif tag=='image':
            call='at_emit_image_loader_hooks('+loans
        else:
            call='at_swift_hooks_emit(flags: '+literal(bits)+', host_only: '+str(tag=='host').lower()+', '+loans
    else:
        raise ValueError(tag)
    size=len(data(expected))
    return f'''@export_abi
pub fn test_at_{tag}_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{max(size,1)}]=fixed_new()
	let n={call}, edit dst: dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(expected)})
'''

def rows():
    return [json.loads(l) for l in gzip.decompress(Path('oracle/hooks.jsonl.gz').read_bytes()).splitlines()]

def survey():
    return '\n'.join(vector(i,row) for i,row in enumerate(rows()))

workers='reports uses_transform clock own_core text_styles navigation native_hints field ibex_carrier tier2 worlds development simulator'

def edge(i,row):
    tag,*a=row
    statements=[]
    ret=''
    if tag in ('env','option','worker'):
        w=25
        stage=2
        present=True
        if tag=='worker':
            w,result=a
            present=False
            raw=''
        elif tag=='env':
            raw,result,r=a
            w|=6144
            stage=1
        else:
            options,raw,result,r=a
            w|=options<<11
        params=f'stage: {stage}, present: {str(present).lower()}, data: {literal(raw)}'
        ret=f'at_worker_engine_enabled({flags(workers,w)}, {params})=={int(result)}'
        if tag!='worker':
            ret+=f' and at_row_raster_enabled({flags("reports development simulator",1|((w>>10)&6))}, {params})=={int(r)}'
    else:
        error=False
        if tag=='bridge':
            mask,expected=a
            call='at_attach_optional_bridges(root: b"work/", '+flags('gestures layout_pan ibex_carrier row_raster',mask)
        elif tag=='attach':
            root,enabled,expected=a
            call=f'at_sdui_attach(root: {literal(root)}, enabled: {str(enabled).lower()}'
        elif tag=='command':
            sim,expected=a
            target='aarch64-apple-ios'+('-sim' if sim else '')
            call=f'at_sdui_command(root: b"root", target: {literal(target)}, directory: b"build/"'
            statements.extend(['var triple: FixedArray[u8,32]=fixed_new()',
                f'if at_sdui_target(enabled: true, simulator: {str(sim).lower()}, edit dst: triple.as_mut_slice())!={len(target)} or not triple.as_slice().eq_at(0,{literal(target)}): return false'])
        elif tag=='core':
            doc,path=a
            error=path is None
            expected=path or 'Cargo did not report the pkg archive'
            statements.append('var scratch: FixedArray[u8,2048]=fixed_new()')
            call=f'at_swift_archive_result(messages: {literal(doc)}, library: b"exact_sdui_host", package: b"pkg", edit scratch: scratch.as_mut_slice()'
        elif tag in ('reply','exit'):
            if tag=='exit':
                status,expected=a
                error=True
                doc=expected.split(': ',1)[1] if status==1 else ''
            else:
                sim,doc,error,expected=a
                status=0
            statements+=['var text: FixedArray[u8,2048]=fixed_new()','var scratch: FixedArray[u8,2048]=fixed_new()']
            call=f'at_sdui_result(status: {status}, target: b"T", reply: {literal(doc)}, link: true, edit text: text.as_mut_slice(), edit scratch: scratch.as_mut_slice()'
        else: raise ValueError(tag)
        size=len(data(expected))
        statements.extend([f'var dst: FixedArray[u8,{max(1,size)}]=fixed_new()',f'let count={call}, edit dst: dst.as_mut_slice())'])
        ret=f'count=={size+(int(error)<<32)} and dst.as_slice().eq_at(0,{literal(expected)})'
    statements.append('return '+ret)
    return f'@export_abi\npub fn test_at_{tag}_{i}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(statements)+'\n'

def edges():
    return '\n'.join(edge(i,json.loads(row)) for i,row in enumerate(Path('oracle/edges.jsonl').read_text().splitlines()))

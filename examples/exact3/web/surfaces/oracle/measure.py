from pathlib import Path as P

def tests(lit):
    for i,row in enumerate(P('oracle/modules.tsv').read_text().splitlines()):
        tag,src,expected=row.split('\t')
        size=len(expected)//2
        calls=[('size',f'web_surfaces_brotli_size(source: {lit(src)}, ')]
        if tag=='7':
            calls.append(('stream','web_exact_stream_brotli_bytes('))
        if tag=='6':
            calls.append(('bridge','web_webview_bridge_brotli_bytes('))
        for kind,call in calls:
            yield f'''pub fn test_web_surfaces_compression_{kind}_{i}() -> bool:
\tvar options: FixedArray[u8,2]=fixed_new()
\tvar buf: FixedArray[u8,{max(1,size)}]=fixed_new()
\tlet n={call}edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice())
\treturn n=={size} and options[0]==11 and options[1]==22 and buf.as_slice().eq_at(0,{lit(expected)})
'''
    yield r'''pub fn test_web_surfaces_compression_limits() -> bool:
	var options: FixedArray[u8,2]=fixed_new()
	var buf: FixedArray[u8,2]=fixed_new()
	if web_surfaces_brotli_size(source: b"x", edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice().take_mut(1))!=-1: return false
	if web_surfaces_brotli_size(source: b"x", edit dst: buf.as_mut_slice().take_mut(1), edit options: options.as_mut_slice())!=-1: return false
	if web_surfaces_brotli_size(source: b"\xff", edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice())!=-2: return false
	if web_exact_stream_brotli_bytes(edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice())!=-1: return false
	if web_webview_bridge_brotli_bytes(edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice())!=-1: return false
	if options[0]!=0 or options[1]!=0: return false
	let n=web_surfaces_brotli_size(source: b"x", edit dst: buf.as_mut_slice(), edit options: options.as_mut_slice())
	return n==2 and buf[0]==120 and buf[1]==10 and options[0]==11 and options[1]==22
'''

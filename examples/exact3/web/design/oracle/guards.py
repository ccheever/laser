def guards():
    def guard(label,expr):
        return f'pub fn test_web_design_{label}() -> bool:\n\tvar buf: FixedArray[u8, 64]=fixed_new()\n\treturn {expr}\n'
    for name,fields in [('range','src old value bounds step low high prior'),('table','styles sites hash dials css')]:
        for i,key in enumerate(fields.split()):
            args=', '.join(f'{f}: b"'+('\\xff' if f==key else '1')+'"' for f in fields.split())
            if name=='range': args+=', kind: 1, flags: 0, line: 1, col: 1'
            yield guard(name+'_bad_'+key,f'web_design_{name}({args}, edit dst: buf.as_mut_slice())==-2')
    for k,f in [(3,0),(0,8),(255,255)]:
        yield guard(f'bad_tag_{k}',f'web_design_range(src: b"", old: b"", value: b"", bounds: b"", step: b"", low: b"", high: b"", prior: b"", kind: {k}, flags: {f}, line: 1, col: 1, edit dst: buf.as_mut_slice())==-3')
    for key in ['styles','sites','hash']:
        args=', '.join(f'{f}: b"'+('' if f==key else '1')+'"' for f in 'styles sites hash dials css'.split())
        yield guard('absent_'+key,f'web_design_table({args}, edit dst: buf.as_mut_slice())==-3')
    for i,(setup,file,tag,clip,code) in enumerate([
        ('','x',0,2,1), ('','x',2,3,2), ('',r'\xff',0,3,2),
        ('t[0]=3','',0,3,2), ('t[1]=3','',0,3,2),
        ('t[0]=1\n\ts[0]=1','',0,3,2),
        ('t[0]=1\n\tv[0]=2','',0,3,2),
        ('t[0]=2','',0,3,2), ('t[1]=1','',0,3,2),
        ('t[0]=1','',1,3,0), ('t[0]=2','x',0,3,1),
    ]):
        yield f'''pub fn test_web_design_key_{i}() -> bool:
	var t: FixedArray[u64, 3]=fixed_new()
	var s: FixedArray[u32, 2]=fixed_new()
	var v: FixedArray[u8, 2]=fixed_new()
	var k: FixedArray[u8, 2]=fixed_new()
	{setup}
	let code=web_design_verdict(file: b"{file}", same: {tag}, cost: 1, edit names: k.as_mut_slice(), edit sizes: s.as_mut_slice(), edit seen: v.as_mut_slice(), edit totals: t.as_mut_slice().take_mut({clip}))
	return code=={code} and t[2]=={int(code==0)}
'''

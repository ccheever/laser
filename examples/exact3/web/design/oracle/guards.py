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

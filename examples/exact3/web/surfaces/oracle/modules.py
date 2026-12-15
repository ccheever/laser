from pathlib import Path as P
import re

def module_source(web):
    s=(web/'src/sdui.rs').read_text()
    s=s[s.index('pub const HOST_CORE'):s.index('/// Compresses')]
    s=s.replace('include_str!("sdui/',f'include_str!("{web}/src/sdui/')
    for name in ['webview','stream']:
        text=(web/f'src/sdui/{name}.rs').read_text()
        s+=re.search(r'pub const \w+_MJS: .*',text)[0].replace('include_str!("',f'include_str!("{web}/src/sdui/')+'\n'
    sample=re.search(r'let sample = (.*);',(web/'src/sdui.rs').read_text())[1]
    return s+'const SAMPLE:&str='+sample+';\n'

def module_tests(lit):
    tests=[]
    for i,row in enumerate(P('oracle/modules.tsv').read_text().splitlines()):
        tag,src,expected=row.split('\t')
        n=len(expected)//2
        size=len(src)//2
        prepare=''
        source=lit(src)
        if int(tag)>=0:
            prepare=f'''var raw: FixedArray[u8,{size}]=fixed_new()
\tif web_surfaces_asset(tag: {tag}, edit dst: raw.as_mut_slice())!={size}: return false
\tif not raw.as_slice().eq_at(0,{source}): return false
\t'''
            source='raw.as_slice()'
        tests.append(f'''pub fn test_web_surfaces_module_{i}() -> bool:
\t{prepare}var buf: FixedArray[u8,{max(n,1)}]=fixed_new()
\tlet n=web_emit_module_js(source: {source}, edit dst: buf.as_mut_slice())
\treturn n=={n} and buf.as_slice().eq_at(0,{lit(expected)})
''')
    return '\n'.join(tests)

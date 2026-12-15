from pathlib import Path
import os, subprocess, sys

def lit(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'

def generate():
    lines = [Path('pages_test.lsrk').read_text()]
    paths=['pub fn test_cli_page_claims() -> bool:', '\tfacets no_gc, fuel',
           '\tvar words: FixedArray[u32,2048]=fixed_new()',
           '\tif not cli_page_begin(edit h: words.as_mut_slice()): return false']
    for i,line in enumerate(Path('vectors.tsv').read_text().splitlines()):
        kind,*args,want = line.split('\t')
        if kind=='path':
            mode,owner,pattern,raw,url,key,other=args
            paths.append(f'\tif not cli_check_page(mode: {mode},owner: {owner},pattern: {lit(pattern)},raw: {lit(raw)},url: {lit(url)},key: {lit(key)},other: {other},status: {want},edit h: words.as_mut_slice()): return false')
            continue
        lines += [f'pub fn test_cli_{kind}_{i}() -> bool:', '\tfacets no_gc, fuel']
        if kind=='segment':
            call = f'cli_validate_segment(raw: {lit(args[0])})'
        elif kind=='typed':
            call = f'cli_validate_typed_param(raw: {lit(args[1])},kind: {args[0]},variants: {lit("52656400626c756500")})'
        elif kind=='credit':
            call = f'cli_page_credit(total: {args[0]},count: {args[1]})'
        else:
            raise ValueError(kind)
        lines.append(f'\treturn {call}=={want}')
    return '\n'.join(lines+paths+['\treturn true'])+'\n'

if __name__=='__main__':
    source = Path('assertions.lsrk').read_text()
    Path('tests.lsrk').write_text(source+'\n'+generate())
    sys.exit(subprocess.call([os.environ['LASER'],'test','tests.lsrk']))

def join(directory):
    import re
    def tabs(m):
        return '\t'*(len(m[0])//2)
    return '\n'.join(re.sub('^ +',tabs,(directory/name).read_text(),flags=re.M)
        for name in ['segment.lsrk','vendor/location/store.lsrk','vendor/location/url.lsrk','route_pages.lsrk'])

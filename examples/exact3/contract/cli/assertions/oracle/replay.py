from pathlib import Path
import os, subprocess, sys

def lit(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'

def generate():
    lines = []
    for i,line in enumerate(Path('vectors.tsv').read_text().splitlines()):
        kind,*args,want = line.split('\t')
        lines += [f'pub fn test_cli_{kind}_{i}() -> bool:', '\tfacets no_gc, fuel']
        if kind=='segment':
            call = f'cli_validate_segment(raw: {lit(args[0])})'
        else:
            raise ValueError(kind)
        lines.append(f'\treturn {call}=={want}')
    return '\n'.join(lines)+'\n'

if __name__=='__main__':
    source = Path('assertions.lsrk').read_text()
    Path('tests.lsrk').write_text(source+'\n'+generate())
    sys.exit(subprocess.call([os.environ['LASER'],'test','tests.lsrk']))

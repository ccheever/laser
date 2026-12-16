"""Replay the admitted original Rust vectors through deliberately short loans."""
import csv
from pathlib import Path

here = Path(__file__).resolve().parent


def literal(value):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(value.replace('-','')))+'"'


def generate(work, vectors):
    base = (here/'paged.lsrk').read_text()
    programs = []
    with vectors.open() as stream:
        for i, (kind,*args,want) in enumerate(csv.reader(stream,delimiter='\t')):
            if kind in ('quote','excerpt'):
                if kind=='excerpt' and args.pop(0) not in ('2','3'):
                    continue  # Missing coordinates and I/O requests have no field to page.
                line,col,end,text = args
                call = (f'quote(text: {literal(text)}, direct: {str(kind=="quote").lower()}, '
                        f'line: {line}, col: {col}, end_col: {end}')
            else:
                names = ('path','a','b') if kind=='diff' else ('buf','packed')
                call = kind+'('+', '.join(name+': '+literal(arg) for name,arg in zip(names,args))
            programs.append(f'\npub fn test_cli_page_{kind}_{i}() -> bool:\n\tfacets no_gc, fuel\n'
                            f'\treturn cli_page_{call}, expected: {literal(want)})\n')
    (work/'wide_test.lsrk').write_text(base+''.join(programs))
    return len(programs)


if __name__=='__main__':
    import sys
    print(generate(Path(sys.argv[1]),Path(sys.argv[2])))

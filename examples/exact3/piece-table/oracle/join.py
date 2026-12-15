from pathlib import Path
import sys,os
s=Path(sys.argv[1])
prefix='pt' if Path.cwd().name=='piece-table' else 'dg'
def literal(path):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in path.read_bytes())+'"'
src=''.join(p.read_text()+'\n' for p in sorted(Path().glob('*.lsrk')))
if prefix=='dg':
    ref=Path(os.environ['LANE_ROOT'])/'rust/diag/tables'
    src+='const DG_SCHEMA: Slice[u8]='+literal(ref/'record.schema.json')+'\n'
    src+='const DG_TABLE: Slice[u8]='+literal(ref/'diagnostics.toml')+'\n'
(s/'port.lsrk').write_text(src)
src+=Path('oracle/replay.lsrk').read_text()
for i,call in enumerate((s/'vectors').read_text().splitlines()):
    src+=f'\npub fn test_{prefix}_vector_{i:03}() -> bool:\n\tfacets no_gc, fuel\n\treturn {call}\n'
(s/'replay.lsrk').write_text(src)

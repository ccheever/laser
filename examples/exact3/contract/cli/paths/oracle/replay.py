"""Generate K calls from the committed Rust transcripts."""
from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in s)+'"'


def root():
    out = [Path('root_test.in').read_text()]
    for idx, row in enumerate(Path('root.tsv').read_text().splitlines()):
        named, manifest, exe, err, hit, published, output, *requests = row.split('\t')
        args = []
        for field in [named, manifest, exe]:
            args.extend([str(field!='-').lower(),literal(bytes.fromhex(field) if field!='-' else b'')])
        trace = bytearray()
        for request in requests:
            code, data = request.split(':')
            raw = bytes.fromhex(data)
            assert len(raw) < 256
            trace.extend([int(code),len(raw)])
            trace.extend(raw)
        args.extend([str(err=='1').lower(),hit,str(published=='1').lower(),
                     literal(bytes.fromhex(output)),literal(trace)])
        keys = "has_named named has_manifest manifest has_exe exe bad hit published expected trace".split()
        assert len(args)==len(keys)
        args = [k+': '+v for k,v in zip(keys,args)]
        out.extend([f'pub fn test_cli_root_{idx}() -> bool:', '\tfacets no_gc, fuel',
                    '\treturn cli_trace_root('+', '.join(args)+')',''])
    Path('root_test.lsrk').write_text('\n'.join(out)+'\n')


root()

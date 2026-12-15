"""Pack recorded Rust I/O frames for direct K replay."""
from pathlib import Path


def literal(s):
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in s)+'"'


def compact(data, calls):
    out = bytearray()
    while data:
        if calls:
            out.extend(data[:2])
            data = data[2:]
        for _ in range(3 if calls else 1):
            n = int.from_bytes(data[:4],'little')
            assert len(data)>=4+n
            out.append(n)
            out.extend(data[4:4+n])
            data = data[4+n:]
    return bytes(out)


tests = {m:[Path(m+'_test.in').read_text()] for m in ['resolve','package']}
for i,line in enumerate(Path('resolution.tsv').read_text().splitlines()):
    module,tag,mode,spec,kind,reason,*encoded = line.split('\t')
    raw,key,name,version,root,manifest,watch,unread,ops = [
        bytes.fromhex(x) if x!='-' else b'' for x in [spec,*encoded]]
    args = [f'tag: {tag}',f'mode: {mode}',f'spec: {literal(raw)}',
            f'kind: {kind}',f'reason: {reason}',f'key: {literal(key)}',
            f'watch: {literal(compact(watch,False))}',f'unread: {literal(unread)}',
            f'ops: {literal(compact(ops,True))}']
    if module=='package':
        args.extend([f'name: {literal(name)}',f'version: {literal(version)}',
                     f'root: {literal(root)}',f'manifest: {literal(manifest)}'])
    tests[module].extend([f'pub fn test_cli_{module}_{i}() -> bool:', '\tfacets no_gc, fuel',
                          f'\treturn cli_trace_{module}('+', '.join(args)+')',''])
for module,lines in tests.items():
    Path(module+'_test.lsrk').write_text('\n'.join(lines)+'\n')

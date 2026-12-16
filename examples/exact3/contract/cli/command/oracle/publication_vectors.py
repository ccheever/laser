"""Publication names, sidecar order, usage modes and command diagnostics."""
from pathlib import Path
from verify_vectors import literal

def generate(g):
    tests=[Path(__file__).with_name('publication.in').read_text()]
    def test(expr):
        tests.append(f'pub fn test_cli_publication_{len(tests)}() -> bool:\n\treturn {expr}\n')
    def lit(s):return literal(s.encode())
    def argv(args):return literal(b''.join(a.encode()+b'\0' for a in args.split()))
    for args,expected in [('',2),('--help',1),('-h',1),('p',0),('p --json',0),('--json bad p',3),
            ('--oops --json',3),('--oops --jsonx',2),('--oops a--json',2),('--oops a -h',2),('-h --json',3)]:
        test(f'cli_pub_mode(args: {argv(args)},expected: {expected})')
    for args,ok,no in [('',290,290),('-h',190,190),('dir',141,242),('dir --json',140,100),('dir --json -h',290,290)]:
        test(f'cli_pub_preflight(args: {argv(args)},yes: {ok},no: {no})')
    for path in ['hello.contract','/hello.contract','a/b','a//./b','d 日/c.contract']:
        parent=str(Path(path).parent)
        for i,expected in enumerate([parent.rstrip('/')+'/app.ts',path+'.d.ts',path+'.map.json'],1):
            test(f'cli_pub_path(op: {i},path: {lit(path)},expected: {lit(expected)})')
    src=''.join((g.rust/'contract/cli/src'/name).read_text() for name in ['build.rs','build/ts.rs'])
    for op,key in [(31,'build-usage'),(32,'build-stdin'),(35,'types'),(36,'output-write'),(37,'typescript-unsupported'),
                   (38,'build-entry'),(7,'ts-tools-missing'),*((i,'ts-driver') for i in range(8,12))]:
        fault='contract-'+key
        assert '"'+fault+'"' in src
        test(f'cli_pub_path(op: {op},path: b"",expected: {lit(fault)})')
    for flags in range(16):
        rows=[j+1 for j in range(3) if flags&(1<<j) and (j!=2 or flags<8)]
        test(f'cli_pub_item(op: 14,flags: {flags},expected: {literal(bytes(rows))})')
    for op,flags,rows in [(25,0,[4]),(25,2,[2]),(15,7,[]),(0,0,[])]:
        test(f'cli_pub_item(op: {op},flags: {flags},expected: {literal(bytes(rows))})')
    (g.work/'publication_test.lsrk').write_text('\n'.join(tests))

from pathlib import Path


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def headers():
    print("""pub fn test_gc_saves_count() -> bool:
	return gc_saves_fits(0) and gc_saves_fits(4294967295) and not gc_saves_fits(4294967296) and not gc_saves_fits(18446744073709551615)
""")
    for i, line in enumerate(Path('heads.tsv').read_text().splitlines()):
        raw, expected = line.split('\t')
        print(f'pub fn test_gc_saves_head_{i}() -> bool:')
        print(f'\tlet h=gc_saves_head({literal(bytes.fromhex(raw))})')
        fields = ['code', 'version', 'logic', 'content', 'at']
        values = expected.split()
        if len(values) != len(fields):
            raise ValueError(f'header row {i} has {len(values)} fields, expected {len(fields)}')
        print('\treturn ' + ' and '.join(f'h.{k}=={v}' for k, v in zip(fields, values)))


def inspect():
    print(Path(__file__).with_name('inspect.lsrk').read_text())
    for i, line in enumerate(dict.fromkeys(Path('cases.tsv').read_text().splitlines())):
        raw, code, want = line.split('\t')
        print(f'pub fn test_gc_saves_case_{i}() -> bool:')
        print(f'\treturn gc_saves_case(src: {literal(bytes.fromhex(raw))}, code: {code}, meta: {literal(bytes.fromhex(want))})')


if __name__ == '__main__':
    import sys
    group = sys.argv[1] if len(sys.argv)>1 else 'all'
    if group in ('all','head'):
        headers()
    if group in ('all','parse','inspect'):
        inspect()
    if group in ('all','routes','adopt'):
        from routes import routes
        routes()
    if group in ('all','write'):
        from writers import write
        write(literal)
    if group in ('all','digest'):
        from writers import digest
        digest(literal)
    if group in ('all','plan'):
        print(Path(__file__).with_name('plan_tests.lsrk').read_text())
    for name in ('digest','write'):
        if group in ('all',name):
            from writers import capability_tests
            capability_tests(literal,name)
    if group in ('all','report'):
        print(Path(__file__).with_name('report_tests.lsrk').read_text())
        for line in Path('work.tsv').read_text().splitlines():
            n,scan,work=line.split()
            if int(n)<=256:
                print(f'pub fn test_gc_saves_work_{n}_{scan}() -> bool:')
                print(f'\treturn gc_saves_test_work(n: {n}, scan: {scan}, work: {work})')
    from limits import input_limits, parse_limits, write_limits, digest_limits
    for name,run in [('parse',parse_limits),('inspect',input_limits),('write',write_limits),('digest',digest_limits)]:
        if group in ('all',name):
            run(literal)
    for name in ('capabilities','arrange','description','staging','scalar','active','directories','fragments','transforms','graphs','columns','hooks'):
        if group in ('all', name):
            print(Path(__file__).with_name(name+'_tests.lsrk').read_text())
    if group in ('all','catalog','claims'):
        raw=Path(__file__).with_name('published.tsv').read_text().splitlines()[0]
        print('const GC_SAVES_PUBLISHED: Slice[u8]='+literal(bytes.fromhex(raw[1:-1].replace(',',''))))
    for name in ('catalog','roots','continuation','candidate','stream','claims','register','prepared','transfer'):
        if group in ('all',name):
            print(Path(__file__).with_name(name+'_tests.lsrk').read_text())
    if group=='all':
        # The richer authoring metadata is absent from sim::Description.
        # Exercise its actual registered fixtures without inventing fields.
        for provider in ('describe','listing','adopted'):
            path=Path(__file__).resolve().parents[2]/'shared'/(provider+'_test.lsrk')
            print('\n'.join(line for line in path.read_text().splitlines() if not line.startswith('from ')))

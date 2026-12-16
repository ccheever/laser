import shutil
from group_runner import run, work, oracle, rustc, rust, evidence


def extract_search():
    data = (rust/'contract/cli/src/sources/data.rs').read_text()
    (work/'ts_file.in').write_text(data[data.index('fn ts_file('):data.index('\n}',data.index('fn ts_file('))+2])


def source_oracles():
    extract_search()
    for name in ['data','graph']:
        shutil.copyfile(oracle/(name+'.rs'),work/(name+'.rs'))
        rustc(name,name)
        text = run(2,name,['./'+name])
        assert text == (oracle/('tail' if name=='graph' else 'data')/(name+'.tsv')).read_text()
        evidence['rungs']['2'][-1]['observations'] = len(text.splitlines())


def literal(text):
    return 'b"'+''.join('\\x%02x'%b for b in text.encode())+'"'


def digest_tests():
    import json
    cases = [json.loads(line) for line in (oracle/'inputs.jsonl').read_text().splitlines()]
    checks = [(oracle/'load_tests.lsrk').read_text()]
    for i, (_, text, _, digest) in enumerate(cases):
        checks.append(f'pub fn test_cli_graph_revision_{i}() -> bool:\n\treturn cli_graph_hash_test(text: {literal(text)}, expected: b"{digest}")')
    (work/'load_test.lsrk').write_text('\n'.join(checks)+'\n')


def hash_bench():
    shutil.copyfile(rust/'contract/corpus/let.contract',work/'let.contract')
    shutil.copyfile(oracle/'hash_bench.rs',work/'hash_bench.rs')
    rustc('hash_bench','hash_bench','-L','native=.','-l','static=load')
    samples = run(2,'hash_bench',['./hash_bench'])
    print(samples)


def data_tests():
    tests = [(oracle/'data_tests.lsrk').read_text()]
    for i, row in enumerate((oracle/'data/data.tsv').read_text().splitlines()):
        name, mask, chosen = row.split('\t')
        expected = '' if chosen=='-' else chosen
        if i%16==0:
            tests.append(f'pub fn test_cli_graph_search_{i}() -> bool:')
        tests.append(f'\tif not cli_graph_choose(base: {literal(name)}, present: {mask}, expected: {literal(expected)}): return false')
        if i%16==15:
            tests.append('\treturn true')
    (work/'data_test.lsrk').write_text('\n'.join(tests)+'\n')


def tail_tests():
    files=['app.contract','helper.contract','missing.forma','a.json','bb.json','zz.json','missing.contract']
    issues=['contract-use-cycle','contract-use-unreadable','syntax-expected-declaration']
    def pack(names, lookup):
        return literal(''.join(chr(lookup.index(n)+1) for n in names.split(',') if n))
    walk=(oracle/'walk_tests.lsrk').read_text().splitlines()
    tests=[walk[0],(oracle/'tail_tests.lsrk').read_text(),'\n'.join(walk[2:])]
    for row in (oracle/'tail/graph.tsv').read_text().splitlines():
        i, named, sources, visits, errors, digest = row.split('\t')
        tests.append(f'pub fn test_cli_graph_tail_{i}_{named}() -> bool:\n'
                     f'\treturn cli_graph_tail_case(mode: {i}, design: {3 if named=="true" else 4294967295}, budget: 0, '
                     f'expected: {pack(sources,files)}, paths: {pack(visits,files)}, ids: {pack(errors,issues)})')
    for module in ['walk','tail']:
        (work/(module+'_test.lsrk')).write_text('\n'.join(tests)+'\n')


def search_bench():
    extract_search()
    shutil.copyfile(oracle/'search_bench.rs',work/'search_bench.rs')
    rustc('search_bench','search_bench','-L','native=.','-l','static=data','-l','static=tail')
    print(run(2,'search_bench',['./search_bench']))


def walk_bench():
    from group_runner import laser
    for ext in ['lsrk', 'rs']:
        name = 'walk_bench.'+ext
        shutil.copyfile(oracle/name, work/name)
    run(1, 'build_walk_bench', [laser, 'build', 'walk_bench.lsrk', '--release', '--lean',
                                '--static-lib', 'libwalk_bench.a', '--emit-abi', 'perf'])
    rustc('walk_bench', 'walk_bench', '-L', 'native=.', '-l', 'static=walk_bench')
    print(run(2, 'walk_bench', ['./walk_bench']))


def fixture_tests():
    import json
    shutil.copyfile(oracle/'inputs.jsonl',work/'inputs.jsonl')
    shutil.copyfile(oracle/'fixture.rs',work/'fixture.rs')
    rustc('fixture','fixture',deps=['serde_json'])
    rows=run(2,'fixture',['./fixture'])
    assert rows==(oracle/'fixture/rows.tsv').read_text()
    cases=(oracle/'inputs.jsonl').read_text().splitlines()
    tests=[(oracle/'fixture_tests.lsrk').read_text()]
    assert len(cases)==len(rows.splitlines())
    for i,(case,row) in enumerate(zip(cases,rows.splitlines())):
        name,text,manifest,digest=json.loads(case)
        index,test,count,visits,packages,owners,errors,code=row.split('\t')
        assert int(index)==i and test==name and packages==owners=='0' and not errors
        assert not any(line.strip().startswith(('use ','members ')) for line in text.splitlines())
        obj=json.loads(manifest) if manifest else {}
        def width(k):
            return len(obj[k]) if isinstance(obj.get(k),(dict,list)) else 0
        tests.append(f'pub fn test_cli_graph_{name.split("::")[0]}_{i}() -> bool:\n'
                     f'\treturn cli_graph_captured(id: {i},text: {literal(text)},digest: b"{digest}",'
                     f'modules: {width("modules")},hatches: {width("hatches")},code: {code},count: {count},visits: {visits})')
    (work/'fixture_test.lsrk').write_text('\n'.join(tests)+'\n')
    evidence['rungs']['2'][-1]['observations']=len(cases)


def boundaries(count):
    import json
    extract_search()
    block=(work/'ts_file.in').read_text().split('{',1)[1].split('    candidates\n',1)[0]
    (work/'candidates.in').write_text('{'+block+'candidates}')
    shutil.copyfile(oracle/'boundaries.rs',work/'boundaries.rs')
    rustc('boundaries','boundaries','-L','native=.','-l','static=load','-l','static=data','-l','static=static_data')
    counts=json.loads(run(2,'boundaries',['./boundaries',str(count)]))
    fields=['extensions','digests','ts_candidates','inline_flags','byte_limits']
    assert counts==[count]*len(fields)
    evidence['rungs']['2'][-1]['comparisons']=dict(zip(fields,counts))


def ownership_bench():
    from section import sections
    shutil.copyfile(oracle/'ownership_bench.rs',work/'ownership_bench.rs')
    flags = [v for name in sections for v in ('-l','static='+name)]
    rustc('ownership_bench','ownership_bench','-L','native=.',*flags)
    rows=run(2,'ownership_bench',['./ownership_bench'])
    assert len(rows.splitlines())==1+21*len(sections)
    print(rows)

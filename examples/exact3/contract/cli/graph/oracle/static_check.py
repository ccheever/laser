import json
import shutil
from group_runner import rust, oracle, work, evidence, run, rustc


def generate():
    original = (rust/'contract/cli/src/sources/static_data.rs').read_text()
    block = original[original.index('        if !(spec.starts_with'):original.index('        let target = dir.join(spec);')]
    (work/'original.rs').write_text('fn original(spec:&str)->Result<StaticDataFormat,u32>{\n'
                                    'let name="item";let span=();\n'+block+'Ok(format)}\n')
    shutil.copyfile(oracle/'generate.rs',work/'generate.rs')
    run(2,'compile_generate',['rustc','--edition=2024','-O','generate.rs','-L','native=.',
                              '-l','static=static_data','-o','generate'])
    counts = json.loads(run(2,'generate',['./generate']))
    assert sum(counts)==1000000 and all(counts[1:5])
    evidence['rungs']['2'][-1].update(json_text_invalid_unsupported=counts[1:5])


def static():
    generate()
    shutil.copyfile(oracle/'static.rs',work/'static.rs')
    rustc('static','static')
    rows = run(2,'static',['./static'])
    assert (oracle/'static.tsv').read_text()==rows
    evidence['rungs']['2'][-1]['observations']=len(rows.splitlines())
    tests = [(oracle/'static_tests.lsrk').read_text()]
    ids = {'data-path-invalid':3,'data-unsupported-format':4,'data-unreadable':7,
           'data-path-outside-root':6,'data-invalid-utf8':5,'ok':0}
    for i, line in enumerate(rows.splitlines()):
        spec, status, sources, consulted = line.split('\t')
        if spec=='raw':
            assert status=='data-unresolved-path'
            tests.append(f'pub fn test_cli_graph_raw() -> bool:\n\treturn cli_check_text_data_decls(b"\\x01\\x00\\x00")=={int(sources)-1}')
            continue
        path = work/'data-root'/spec
        key = path.resolve()
        exists = key.is_file()
        inside = (work/'data-root').resolve() in key.parents
        data = key.read_bytes() if exists else b''
        tests.append(f'pub fn test_cli_graph_file_{i}() -> bool:\n'
                     f'\treturn cli_graph_file(spec: b"{spec}", path: b"{key.name}", '
                     f'key: {1 if exists else 4294967295}, inside: {str(inside).lower()}, '
                     f'data: b"'+''.join('\\x%02x'%v for v in data)+'", '
                     f'status: {ids[status]}, count: {sources}, visits: {consulted})')
    (work/'static_data_test.lsrk').write_text('\n'.join(tests)+'\n')

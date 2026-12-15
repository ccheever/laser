"""Call private paint through its verbatim unit test and wider generated inputs."""
import os
import stock
import json
from pathlib import Path


def harvest(c):
    engine = c.rust / 'engine/core-engine/src'
    oracle = Path('oracle').resolve()
    work = c.scratch
    os.environ.update(CE_ORACLE=str(oracle), CE_WORK=str(work))
    rows = work / 'paint.jsonl'
    rows.unlink(missing_ok=True)
    os.environ['CE_PAINT_ROWS'] = str(rows)
    border = (engine / 'border.rs').read_text()
    (work / 'private_tests.rs').write_text(border[border.index('#[cfg(test)]\nmod tests'):])
    # Use the pin's exact side insertion helper with the unchanged border module.
    pub = (engine / 'publication.rs').read_text()
    side = pub[pub.index('pub(super) fn side<'):pub.index('/// The kind of a control')]
    src = work / 'capture.rs'
    src.write_text(f"""
    mod publication {{
        use exact_scene::Sides;
        {side}
    }}
    #[path="{engine}/border.rs"] mod border;
    #[path="{oracle}/paint.rs"] mod capture;
    #[test] fn linked() {{
        assert_eq!(border::inset_rgba(0xf1123311,true),exact_core_engine::inset_rgba(0xf1123311,true));
    }}
""")
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    report = stock.artifacts(c)
    libs = {}
    dirs = set()
    for line in report.splitlines():
        if line.startswith('{'):
            event = json.loads(line)
            for path in event.get("filenames", []):
                if path.endswith((".rlib", ".so")):
                    dirs.add(Path(path).parent)
                    libs[event["target"]["name"]] = path
    args = [a for d in sorted(dirs) for a in ('-L', d)]
    for name in ('exact_core', 'exact_core_plan', 'exact_scene', 'exact_plan',
                 'exact_core_engine', 'exact_schema'):
        args += ['--extern', f'{name}={libs[name]}']
    for flags in ([], ['--cfg', 'exact_no_scene_colours']):
        binary = work / 'capture'
        c.run(compiler, '--edition=2021', '-Awarnings', '--test', *args, *flags, src, '-o', binary)
        c.run(binary, '--test-threads=1')
    return rows.read_text()


def test(c, src):
    captured = harvest(c)
    assert captured == Path("oracle/paint.jsonl").read_text()
    replay(c, src, captured)


def replay(c, src, captured):
    import struct
    from sides import literal
    rows = [json.loads(row) for row in captured.splitlines()]
    tests = Path("oracle/row_test.lsrk").read_text()
    for i in range(0, len(rows), 6):
        tests += f"\n@export_abi\nfn test_ce_row_{i}() -> bool:\n\tfacets fuel\n"
        for words, status, result in rows[i:i+6]:
            data = struct.pack("<76I", *words, status, *result)
            tests += f"\tif not ce_test_paint({literal(data)}): return false\n"
        tests += "\treturn true\n"
    entry = c.replay('border', src, tests, [
        ('border switch', '(mode&1)!=0', '(mode&1)==0'),
        ('width', 'dst[at]=src[4+i]', 'dst[at]=0'),
        ('selected', '(src[35]&(1<<i))!=0', '(src[35]&(1<<i))==0'),
        ('role', 'dst[24+i]=2', 'dst[24+i]=3'),
        ('unknown', 'if dst[i]>44', 'if dst[i]>45'),
        ('missing role', 'if not scene: return 5', 'if not scene: return 4'),
        ('inset', 'i==0 or i==3', 'i==0 or i==1'),
        ('inset mask', 'if inset and scene:', 'if inset and not scene:'),
        ('text role', 'dst[28]=ink', 'dst[28]=0'),
        ('short output', 'dst.len<31', 'dst.len<30'),
        ('ancestor', 'if src[2]==0: count=2', 'if src[2]==1: count=2'),
        ('partial row', 'src.len%6!=0 or dst.len<11', 'false or dst.len<11'),
        ('vector destination', 'src.len%6!=0 or dst.len<11', 'src.len%6!=0 or dst.len<=11'),
        ('parent role', '(src[4]&255)!=2 and (src[4]&255)!=13', '(src[4]&255)!=2 and (src[4]&255)!=12'),
        ('vector refusal', 'a!=2 and a!=13', 'a!=2 and a!=12'),
        ('tint', 'if role>44:', 'if role>45:'),
        ('diagnostic', 'raw.len-trim.a<6', 'raw.len-trim.a<7'),
    ])
    entry['vectors'] = len(rows)
    entry['commands'].append(stock.description + ' then rustc --test capture.rs with and without --cfg exact_no_scene_colours')

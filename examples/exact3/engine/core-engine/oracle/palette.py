"""Private vector, raster and diagnostic paths against stock readers."""
from pathlib import Path
import json
import ancestors
import struct
import shutil
from sides import literal
from stack import driver, boolean


def harvest(c):
    engine = c.rust / 'engine/core-engine/src'
    pub = (engine / 'publication.rs').read_text()
    side = pub[pub.index('pub(super) fn side<'):pub.index('/// The kind of a control')]
    src = c.scratch / "palette.rs"
    src.write_text(f"""
    mod publication {{
        use exact_scene::Sides;
        {side}
    }}
    #[path="{engine}/border.rs"] mod border;
    """ + Path("oracle/palette.rs").read_text())
    flags = ['--cfg', 'exact_canvas_images', '--cfg', 'feature="development"']
    def both(options):
        return driver(c, src, options) + driver(c, src, options + ['--cfg', 'exact_no_scene_colours'])

    text = both(flags)
    # The default Cargo suite does not enable these two code paths.
    # Compile their forwarding bodies with the same readers and inputs.
    border = (engine / 'border.rs').read_text()
    header = border[:border.index('#[derive(Clone, Copy)]')]
    proxy = c.scratch / 'ce_border.rs'
    proxy.write_text(header + Path("oracle/adapter/border.rs").read_text())
    shutil.copy("oracle/adapter/row.rs", c.scratch / 'ce_row.rs')
    src.write_text(src.read_text().replace(str(engine / 'border.rs'), str(proxy)))
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    lib = c.scratch / 'libce_bindings.rlib'
    c.run(compiler, '--edition=2021', '-Awarnings', '--crate-name=ce_bindings',
          '--crate-type=rlib', c.abi / 'paint.rs', '-o', lib)
    adapted = both(flags + ['--extern', f'ce_bindings={lib}', '-L', c.abi, '-lstatic=paint'])
    assert adapted == text
    return text


def replay(c, src, text):
    tests = '\n' + Path("oracle/palette_test.lsrk").read_text() + ancestors.tests()
    rows = list(map(json.loads, text.splitlines()))
    for i in range(0, len(rows), 8):
        tests += f"\n@export_abi\nfn test_ce_palette_{i}() -> bool:\n\tfacets fuel\n"
        for kind, *args in rows[i:i+8]:
            if kind == 'tint':
                scene, tint, style, status, result = args
                data = struct.pack("<11I", scene, *tint, *style, status, *result)
                tests += f"\tif not ce_test_tint({literal(data)}): return false\n"
            elif kind == 'vector':
                words, status, result = args
                data = struct.pack("<24I", *words, status, *result)
                tests += f"\tif not ce_test_vector({literal(data)}): return false\n"
            else:
                assert kind == 'unsupported'
                bindings, answer = args
                assert len(answer) <= 1
                for style, slot, code, word in bindings:
                    if answer:
                        assert len(bindings) == 1 and answer[0][0] == 0 and answer[0][2] == word
                    tag = ['','background-color','color'].index(answer[0][1]) if answer else 0
                    params = f'style:{boolean(style)},id:{slot},code:{literal(code)}'
                    tests += f"\tif ce_unsupported({params},raw:{literal(word.encode())})!={tag}: return false\n"
                    if tag:
                        tests += f"\tif ce_literal_id({params})!=1: return false\n"
        tests += "\treturn true\n"
    entry = c.replay('palette', src, tests, [
        ('chain site', 'if available: return 2\n\t\treturn 5', 'if available: return 4\n\t\treturn 5'),
        ('chain advance', 'if available: return 3\n\t\treturn 4', 'if available: return 3\n\t\treturn 5'),
        ('chain missing', 'if row[6+at]==0 and', 'if row[6+at]!=0 and'),
        ('chain dark', 'row[8+at]=parent[at+2]', 'row[8+at]=parent[at+1]'),
        ('chain role', 'number:role)', 'number:role+%1)'),
        ('chain message', 'b"unknown raster tint role"', 'b"unknown raster role"'),
        ('live diagnostic request', 'cursor[2]=start+cursor[1]', 'cursor[2]=start'),
        ('live diagnostic resume', 'else if prior==1: return SC_NONE', 'else if prior==1: return 0'),
        ('node order', 'start=nodes[2*i]', 'start=0'),
        ('binding cursor', 'if requested!=0:\n\t\t\tcursor[2]', 'if requested!=0:\n\t\t\tcursor[1]=j\n\t\t\tcursor[2]'),
        ('binding field', 'style:field>=65536', 'style:field<65536'),
        ('label index', 'as_u32(requested-1)', 'as_u32(requested)'),
        ('diagnostic kind', 'if tag!=0: return tag+1', 'if tag!=0: return tag'),
        ('invalid tag', 'if code>4 or code==0: return false', 'if false: return false'),
        ('one parent', 'if src.len<12 or src.len%6!=0 or src[2]==0', 'if src.len<=12 or src.len%6!=0 or src[2]==0'),
        ('absent fill', 'var fill=false', 'var fill=true'),
        ('current colour', 'dst[pos+1]=light', 'dst[pos+1]=dark'),
        ('current pair', 'if (style&4)!=0: b=src[5]', 'if (style&4)!=0: b=src[4]'),
        ('fill', 'var tag=2-channel', 'var tag=1+channel'),
        ('stroke pair', 'dst[pos+2]=b', 'dst[pos+2]=a'),
        ('role refusal', 'if code==4 and a!=2 and a!=13', 'if code==4 and a!=2 and a!=12'),
        ('raster pair', 'if (style&4)!=0: dst[1]=dark', 'if (style&4)!=0: dst[1]=light'),
        ('raster fallback', 'if not scene: return 2', 'if not scene: return 3'),
        ('tint diagnostic', 'if not scene: return 3', 'if not scene: return 2'),
        ('whitespace', 'raw.eq_at(trim.a,b"color(")', 'raw.eq_at(0,b"color(")'),
        ('development property', 'if id==47: return 1', 'if id==47: return 2'),
        ('string lookup', 'return literal[2]+1', 'return literal[2]+2'),
    ])
    entry.update(vectors=len(rows), kinds={kind:sum(r[0] == kind for r in rows)
                 for kind in sorted(set(r[0] for r in rows))})
    entry['commands'].append('rustc palette.rs --cfg exact_canvas_images --cfg feature="development" with and without --cfg exact_no_scene_colours')


def test(c, src):
    text = harvest(c)
    assert text == Path('oracle/palette.jsonl').read_text()
    rows = ancestors.capture(c)
    assert rows == Path('oracle/ancestors.jsonl').read_text()
    replay(c, src, text)
    entry = c.report['rungs'][2]['palette']
    entry['ancestor_traces'] = len(rows.splitlines())
    entry['commands'].append('rustc ancestors.rs with pinned resolve_vector_paint and adapted method')
    entry['adapter_comparisons'] = len(text.splitlines())
    entry['commands'].append('repeat both builds with adapter/border.rs and generated paint bindings')

"""Generate scene snapshots using the original private stacking module."""
from pathlib import Path
import shutil
import stock
import json
import struct
from sides import literal


def driver(c, src, flags=(), extra=()):
    flags = list(flags)
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    libs = {}
    dirs = set()
    for line in (c.scratch / "libraries.jsonl").read_text().splitlines():
        if line.startswith('{'):
            event = json.loads(line)
            for path in event.get("filenames", []):
                if path.endswith((".rlib", ".so")):
                    dirs.add(Path(path).parent)
                    libs[event["target"]["name"]] = path
    args = [a for d in sorted(dirs) for a in ('-L', d)]
    for name in ('exact_core', 'exact_core_plan', 'exact_scene', 'exact_plan', 'exact_core_engine',
                 'exact_core_link', 'exact_schema', 'exact_engine_api', 'contract', 'serde_json', *extra):
        args += ['--extern', f'{name}={libs[name]}']
    binary = src.with_suffix('')
    c.run(compiler, '--edition=2021', '-Awarnings', *args, *flags, src, '-o', binary)
    return c.run(binary)


def harvest(c):
    pkg = c.rust / 'engine/core-engine'
    stock.artifacts(c)
    src = c.scratch / 'ce_stack.rs'
    src.write_text(Path("oracle/stack.rs").read_text().replace(
        "mod stacking;", '#[path="private/stacking.rs"] mod stacking;').replace(
        'mod absent;', '#[path="private/absent.rs"] mod absent;').replace('../tests/', str(pkg / 'tests') + '/'))
    folder = c.scratch / 'private'
    folder.mkdir(exist_ok=True)
    shutil.copy(pkg / 'src/stacking_absent.rs', folder / 'absent.rs')
    (folder / 'stacking.rs').write_text((pkg / "src/stacking.rs").read_text() + "\n" +
        Path('oracle/adapter/facts.rs').read_text() + "\n" + Path("oracle/observe.rs").read_text())
    import os
    os.environ['CE_PAINT_RS'] = str(c.abi / 'paint.rs')
    with (folder / 'stacking.rs').open('a') as f:
        f.write('\nmod k { include!(env!("CE_PAINT_RS")); }\n')
    return driver(c, src, ['-L', c.abi, '-lstatic=paint', '-Cstrip=debuginfo'])


def boolean(value):
    return str(value).lower()


def tree_bytes(visits, result, charge):
    import struct
    nodes = bytearray()
    kids = []
    for node, value, children in visits:
        kids.extend(children)
        nodes.extend(struct.pack("<IQI", node, value, len(kids)))
    assert len(visits) == 8 and len(kids) == 7
    nodes.extend(struct.pack("<9I", *kids, len(result), charge))
    for node, rank, isolate, policy in result:
        nodes.extend(struct.pack("<IqI", node, rank, isolate | policy << 1))
    nodes.extend(struct.pack("<I", max(len(kids) for _, _, kids in visits)))
    return literal(nodes)


def retained(ops):
    code = ['var rows: FixedArray[u64,7]=fixed_new()', 'var copy: FixedArray[u64,7]=fixed_new()',
            'var writes: u64=0']
    for i, (key, value, erase, answer, count, writes, empty, equal) in enumerate(ops):
        code.extend([
            f'if ce_stack_put(edit rows:rows.as_mut_slice(),id:{key},value:{value},erase:{boolean(erase)})!=0: return false',
            f'writes=ce_written(before:writes,size:0,op:{int(not erase)})',
            f'let n{i}=ce_stack_clone(rows:rows.as_slice(),edit dst:copy.as_mut_slice())',
            f'if n{i}!={count} or ce_stack_count(copy.as_slice())!={count}: return false',
            f'writes=ce_written(before:writes,size:n{i},op:2)',
            f'if writes!={writes} or (n{i}==0)!={boolean(empty)}: return false',
            f'if ce_stack_get(rows:copy.as_slice(),id:{key})!={answer}: return false',
            f'if ce_stack_equal(a:rows.as_slice(),b:copy.as_slice())!={boolean(equal)}: return false',
        ])
    return code


def cases(kind, *row):
    if kind == 'retained':
        return retained(row[0])
    if kind == 'bindings':
        declaration, bindings, result = row
        checks = [f'ce_can_change(declaration:{declaration},style:{boolean(style)},id:{id},code:{literal(code)})'
                  for style, id, code in bindings]
        expr = ' or '.join(checks) or 'false'
        table = bytearray()
        pool = bytearray([255])
        for style, key, code in bindings:
            table.extend(struct.pack('<III', key | (int(style) << 16), len(pool), len(code)))
            pool.extend(code)
        return [f'if ({expr})!={boolean(result)}: return false',
                f'if ce_stack_bindings(declaration:{declaration},bindings:{literal(table)},'
                f'code:{literal(pool)})!={int(result)}: return false']
    if kind == 'read':
        facts, bits, effect = row
        names = ['kind', 'mode', 'display', 'parent', 'z', 'opacity', 'image', 'semantic', 'material']
        assert len(names) == len(facts)
        args = ','.join(key + ':' + (literal(v.encode()) if isinstance(v, str) else str(v))
                        for key, v in zip(names, facts))
        return [f'if ce_stack_read({args})!={bits}: return false',
                f'if ce_stack_effect({bits})!={boolean(effect)}: return false']
    if kind == 'absent':
        change, effect, size, found, empty = row
        return [f'if ce_absent_can_change()!={boolean(change)}: return false',
                'if ce_absent_read()!=0: return false',
                f'if ce_absent_effect(0)!={boolean(effect)}: return false',
                'if ce_absent_visit(node:7,bits:0)!=0: return false',
                f'if ce_absent_publish()!={size}: return false',
                'if ce_absent_new()!=0 or ce_absent_insert(id:7,bits:0)!=0: return false',
                f'if ce_absent_get(7)!={boolean(found)}: return false',
                'if ce_absent_remove(7)!=0: return false',
                f'if ce_absent_empty()!={boolean(empty)}: return false']
    assert kind == 'tree'
    return [f'if not ce_test_tree({tree_bytes(*row)}): return false']


def mutants():
    changes = [
        ('child restoration', 'if reuse: flags[start+i]=as_u32(id)', 'if reuse: flags[start+i]=0'),
        ('staged position', 'if reuse: offset=start', 'if reuse: offset=0'),
        ('owned candidate', 'if not ce_stacking_valid(rows): return SC_NONE\n\tlet need=', 'if ce_stacking_valid(rows): return SC_NONE\n\tlet need='),
        ('owned output', 'dst.len<as_u32(need>>32)', 'dst.len<=as_u32(need>>32)'),
        ('owned mask', 'if not mask.push(0): return SC_NONE', 'if mask.push(0): return SC_NONE'),
        ('stack allocation', 'as_u64(total*3)<<32', 'as_u64(total*2)<<32'),
        ('stack width', 'width=end-prior', 'width=end'),
        ('offset order', 'if end<prior: return 18446744073709551615', 'if end<=prior: return 18446744073709551615'),
        ('stack capacity', 'total>1431655765', 'total>=1431655765'),
        ('outside read', 'if node!=SC_NONE and (node&384)!=0:', 'if node==SC_NONE and (node&384)!=0:'),
        ('semantic request', 'if not read: return 1', 'if not read: return 0'),
        ('popover request', 'if sc_eq(a:semantic,b:b"dialog"): return 0', 'if sc_eq(a:semantic,b:b"dialog"): return 2'),
        ('binding cursor', 'let begin=as_u64(first)+4', 'let begin=as_u64(first)+3'),
        ('binding end', 'if end>4294967299:', 'if end>=4294967299:'),
        ('binding stop', 'if value==1: return 1', 'if value==1: return 0'),
        ('binding extent', 'size>code.len-start', 'size>=code.len-start'),
        ('binding stride', 'let at=12*i', 'let at=0*i'),
        ('binding kind', 'style:field>=65536', 'style:field<65536'),
        ('binding slice', 'code:code.tail(start).take(size)', 'code:code.take(size)'),
        ('empty symbol suffix', 'image.len>=7', 'image.len>7'),
        ('opacity binding', 'id!=48 and id!=86', 'id!=49 and id!=86'),
        ('property binding', 'id!=217 and id!=54', 'id!=218 and id!=54'),
        ('view sentinel', 'if declaration==4294967295: return false', 'if declaration==4294967294: return false'),
        ('constant number', 'if ins.op==0: v=CpLiteral', 'if ins.op==3: v=CpLiteral'),
        ('relative lower bound', 'height= -2147483645', 'height= -2147483644'),
        ('item upper bound', 'height=SC_Z_MAX', 'height=SC_Z_MAX-1'),
        ('dialog', 'semantic,b:b"dialog"', 'semantic,b:b"dialogs"'),
        ('material', 'sc_group(b"materials"),key:s,col:0', 'sc_group(b"materials"),key:s,col:1'),
        ('image', 'image.eq_at(0,b"symbol:")', 'image.eq_at(0,b"Symbol:")'),
        ('popover', '(mode&256)!=0', '(mode&256)==0'),
        ('canvas', 'or kind==10 or (kind==2', 'or kind==11 or (kind==2'),
        ('image tint', '((mode&64)!=0 or symbol)', '((mode&64)==0 or symbol)'),
        ('sticky', '(mode&50)!=0', '(mode&48)!=0'),
        ('scale', '(mode&50)!=0', '(mode&18)!=0'),
        ('opacity threshold', 'f32_from_bits(opacity)<one', 'f32_from_bits(opacity)<=one'),
        ('flex effect', '(bits>>32)&143', '(bits>>32)&399'),
        ('last count', 'if n>=2147483646: return SC_NONE', 'if n>2147483646: return SC_NONE'),
        ('last room', 'if n>=1073741821: return 4294967293', 'if n>=1073741821: return 4294967294'),
        ('map equality', 'if a[i]!=b[i]: return false', 'if a[i]!=b[i]: return true'),
        ('storage growth', 'return n*4+9', 'return n*4+8'),
        ('sorted lookup', 'rows[1+2*mid]<id', 'rows[1+2*mid]<=id'),
        ('replacement', 'rows[2+2*p]=value\n\t\treturn 0', 'rows[2+2*p]=0\n\t\treturn 0'),
        ('removal', 'rows[0]=as_u64(n-1)', 'rows[0]=as_u64(n)'),
        ('copy charge', 'if op==2: return before+as_u64(size)', 'if op==2: return before'),
        ('write charge', 'if op==1: return before+1', 'if op==1: return before+2'),
        ('publish charge', 'return as_u64(n)*2', 'return as_u64(n)*3'),
        ('potential propagation', 'as_u64(exports)<<37', 'as_u64(exports)<<38'),
        ('rank', 'dst[3*count+1]=as_u64(rank)', 'dst[3*count+1]=as_u64(rank)+1'),
        ('policy', '(child>>1)&2', '(child>>1)&0'),
    ]
    text = Path('paint/stacking_absent.lsrk').read_text()
    for part in text.split('@export_abi')[1:]:
        fn = part.strip()
        header, answer = fn.split('return ')
        name = header.split('(')[0].split()[-1]
        changes.append((name, fn, header + 'return ' + {'false':'true','true':'false','0':'1'}[answer]))
    return changes


def replay(c, source, text, mutate=True):
    rows = list(map(json.loads, text.splitlines()))
    tests = '\n' + Path('oracle/stack_test.lsrk').read_text()
    for i in range(0, len(rows), 4):
        tests += f'\n@export_abi\nfn test_ce_stack_{i}() -> bool:\n\tfacets fuel\n'
        for row in rows[i:i+4]:
            tests += ''.join('\t' + code + '\n' for code in cases(*row))
        tests += '\treturn true\n'
    entry = c.replay('stack', source, tests, mutants() if mutate else [])
    entry.update(vectors=len(rows), kinds={kind:sum(r[0] == kind for r in rows)
                 for kind in sorted(set(r[0] for r in rows))})


def binding_trace(c):
    import os
    os.environ['CE_PAINT_RS'] = str(c.abi / 'paint.rs')
    template = Path('oracle/bindings.rs').read_text()
    for tag, path in [('STOCK', c.rust / 'engine/core-engine/src/stacking.rs'),
                      ('ADAPTER', Path('oracle/adapter/stacking.rs'))]:
        body = path.read_text()
        start = body.index('pub(super) fn can_change(')
        stop = body.index('\n}', start) + 2
        method = body[start:stop].replace('plan: &exact_plan::Plan', 'plan: &Probe')
        template = template.replace('    // ' + tag, method)
    probe = c.scratch / 'bindings.rs'
    probe.write_text(template.replace('../tests/', str(c.rust / 'engine/core-engine/tests') + '/'))
    counts = driver(c, probe, ['-L', c.abi, '-lstatic=paint'])
    nodes, reads, skipped = map(int, counts.split())
    assert nodes == 85 and reads and skipped
    return dict(nodes=nodes, reads=reads, skipped=skipped)


def expressions(c):
    import os
    os.environ['CE_PAINT_RS'] = str(c.abi / 'paint.rs')
    probe = c.scratch / 'expressions.rs'
    shutil.copy('oracle/expressions.rs', probe)
    raw = driver(c, probe, ['-O', '-L', c.abi, '-lstatic=paint'])
    dynamic, strings, others = map(int, raw.split())
    assert min(dynamic, strings, others) > 0 and dynamic + strings + others >= 1_000_000
    return dict(seed='7a0149c9', dynamic=dynamic, strings=strings, other_literals=others)


def room_trace(c):
    import os
    os.environ['CE_PAINT_RS'] = str(c.abi / 'paint.rs')
    binary = c.scratch / 'ce_stack_room'
    c.run('rustc', '--edition=2021', '-O', '-Awarnings', 'oracle/stack_room.rs',
          '-L', c.abi, '-lstatic=paint', '-o', binary)
    total, width = map(int, c.run(binary).split())
    assert 0 < width < total
    return dict(seed='c07e125a', valid=500000, malformed=500000,
                children=total, peak_siblings_sum=width)


def test(c, source):
    text = harvest(c)
    assert text == Path('oracle/stack.jsonl').read_text()
    replay(c, source, text)
    results = c.report['rungs'][2]['stack']
    results['commands'].append(stock.description + ' then rustc ce_stack.rs')
    results['stack_requests'] = 256 * 6
    results['workspace'] = room_trace(c)
    results['commands'].append('rustc -O oracle/stack_room.rs and libpaint.a then ce_stack_room')
    results['binding_trace'] = binding_trace(c)
    results['commands'].append('rustc bindings.rs with the pinned and adapted can_change bodies')
    results['generated'] = expressions(c)
    results['commands'].append('rustc -O expressions.rs against the reported artifacts then expressions')
    print('generated expressions', results['generated'], flush=True)

"""Rust's real options parser, including the five original assertions."""
from pathlib import Path
import random,re,json
from verify_vectors import literal

def prepare(rust,work):
    src=(rust/'contract/cli/src/build.rs').read_text()
    parser=src[src.index("struct Options<"):src.index("fn parent(")]
    unit=src[src.index('#[cfg(test)]\nmod options_tests'):]
    profile=(rust/'contract/lower/src/fields.rs').read_text()
    profile=profile[profile.index('#[derive(',profile.index('/// The surface a plan')):profile.index('const TYPES:')]
    targets=next(l for l in (rust/'contract/cli/src/module_targets.rs').read_text().splitlines() if l.startswith('pub const MODULE_TARGETS:'))
    prelude='mod contract_lower {\n'+profile+'}\nmod contract {\n'+targets+'\n}\n'
    entry=Path(__file__).with_name('options.rs').read_text()
    (work/'options.rs').write_text(prelude+parser+unit+'\n'+entry)
    vectors=[json.loads('['+re.sub(r',\s*$','',s)+']') for s in re.findall(r'options\(&args\(&\[(.*?)\]\)\)',unit,re.S)]
    assert len(vectors)==5
    for suffix in [['--map'],['--stdin'],['--surface','terminal'],['--surface','gui']]:
        vectors.append(['app.contract','--entry','widget','-o','entry.plan',*suffix])
    rng=random.Random(8227)
    values=['app.contract','日 2','./-h','','-h','-o','--stdin','--json','--bad']
    switches=[['--json'],['--errors-only'],['--map'],['--stdin'],['--dev'],['--skip-typecheck'],['--stdin-as','child.contract'],['-o','out.plan'],['--surface','gui'],['--surface','terminal'],['--entry','card'],['--dep-root','deps']]
    switches+=[['--target',target] for target in ['ios','macos','tvos','android','web','linux','windows','unknown']]
    for items in switches:
        for argv in [items,items+['app.contract'],['app.contract']+items+items,['app.contract']+items[:1]]:
            vectors.append(argv)
    for _ in range(512):
        parts=[rng.choice(switches) for _ in range(rng.randint(0,7))]
        if rng.randrange(3):parts.append([rng.choice(values)])
        if rng.randrange(2):parts.append(['app.contract'])
        rng.shuffle(parts)
        vectors.append([a for p in parts for a in p])
    data=[b''.join(s.encode()+b'\0' for s in argv) for argv in vectors]
    (work/'args.bin').write_bytes(b'\n'.join(data)+b'\n')
    return data

def generate(work,data,output):
    checks=[Path(__file__).with_name('options.in').read_text()]
    rows=output.splitlines()
    assert len(rows)==len(data)
    for i,(raw,line) in enumerate(zip(data,rows)):
        start=f'pub fn test_cli_options_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet data={literal(raw)}\n\tlet r=cli_build_options(args: data)\n'
        if line=='-':checks.append(start+'\treturn not r.valid\n');continue
        fields=line.split(' ')
        assert len(fields)==13
        test=[start,'\tif not r.valid: return false\n']
        for field,value in zip(['input','output','json','errors_only','map','stdin','stdin_as','entry','terminal','dev','skip_typecheck','dep_root','target'],fields):
            if value in ('true','false'):test.append(f'\tif r.{field}!={value}: return false\n')
            elif value=='-':test.append(f'\tif r.{field}!=4294967295: return false\n')
            else:test.append(f'\tif not cli_equal_arg(data:,at: r.{field},value: {literal(bytes.fromhex(value))}): return false\n')
        checks.append(''.join(test)+'\treturn true\n')
    (work/'options_test.lsrk').write_text('\n'.join(checks))
    print(len(data),rows.count('-'),'option cases and rejections')

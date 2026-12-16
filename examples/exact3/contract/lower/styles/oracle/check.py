"""Build the style pass with the shared records and tag descriptors."""
from pathlib import Path
import collections,csv,hashlib,json,os,re,sys,subprocess,tempfile
oracle=Path(__file__).resolve().parent
src=oracle.parent
sys.path.insert(0,str(src.parent/'oracle'))
from join import library,joined
from groups import entries,sources,vendor_deps
from replay import lit
from tool_identity import identity, require_unchanged
from bypass import instrument,refusals
from capture import compile_driver,prepare,tree,target
from mutation_families import audit_families


def prefix_code():
    extra=[Path(name).stem for name in entries(src,'base.txt')]
    numbers=[src.parent/'vendor'/(part+'.lsrk') for part in vendor_deps['styles']]
    # Keep the values implementation in its manifest order. The edit
    # module participates in the role mutation replay below.
    numbers.extend(src.parent/'locales'/(part+'.lsrk') for part in ('intersect','projection','media'))
    numbers.extend(f for f in sources(src.parent/'values')
                   if f.stem in ('overflow', 'format', 'containment'))
    return library(extra=extra,syntax=True)+'\n'+'\n'.join(joined(f).expandtabs(2) for f in numbers)+'\n'+'\n'.join(joined(f) for f in sources(src.parent/'tags'))


def body_code():
    files = [src.parent/'shared/occurrences.lsrk', src.parent/'values/style_syntax.lsrk', src.parent/'values/edits.lsrk', *sources(src)]
    return '\n'+'\n'.join(joined(f) for f in files)


def tests(raw):
    cases=collections.defaultdict(list)
    for tag,key,data,code,expected in csv.reader(raw.splitlines(),delimiter='\t'):
        if tag=='fold':
            test=f'cl_styles_test_fold(mode: {int(key,16)}, graph: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='fold_math':
            test=f'cl_styles_test_math(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='type_bindings':
            test=f'cl_styles_test_type_bindings(input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='stacks':
            test=f'cl_styles_test_stacks(input: {lit(data)}, count: {code}, expected: {lit(expected)})'
        elif tag=='named':
            test=f'cl_styles_test_named(key: {lit(key)}, input: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='faces':
            assert int(code)==len(bytes.fromhex(expected))
            test=f'cl_styles_test_faces(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='budget':
            raw_input=bytes.fromhex(data)
            op=raw_input[0]
            remaining=int.from_bytes(raw_input[1:5],'little')
            count=int.from_bytes(raw_input[5:],'little')
            test=f'cl_styles_fold_charge(remaining: {remaining}, op: {op}, count: {count})=={code}'
        elif tag=='budget_new':
            test=f'cl_styles_fold_budget()=={code}'
        elif tag=='budget_message':
            test=f'cl_styles_test_budget(limit: {code}, at: {lit(data)}, expected: {lit(expected)})'
        elif tag=='state_parts':
            test=f'cl_styles_test_state_parts(key: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='state_press':
            test=f'cl_styles_test_state_press(key: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='state_choose':
            test=f'cl_styles_test_state_choose(input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='state_route':
            test=f'cl_styles_test_state_route(input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='state_fold':
            test=f'cl_styles_test_state_fold(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='state_order':
            test=f'cl_styles_test_state_order(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='state_conditions':
            test=f'cl_styles_test_state_conditions(input: {lit(data)}, expected: {lit(expected)}, request: {code})'
        elif tag=='state_place':
            test=f'cl_styles_test_state_place(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='state_choices':
            test=f'cl_styles_state_choices(kinds: {lit(key)}, strings: {lit(data)})=={code}'
        elif tag=='vertical':
            test=f'cl_styles_test_vertical(text: {lit(key)}, probe: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='shorthand_bind':
            test=f'cl_styles_test_shorthand_bind(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='style_family':
            test=f'cl_values_four_sided({lit(data)})=={str(bool(int(code))).lower()}'
        elif tag=='style_values':
            test=f'cl_styles_test_style_values(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='component':
            test=f'cl_styles_test_component(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='border':
            test=f'cl_styles_test_border(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)}, status: {code})'
        elif tag=='decoration':
            test=f'cl_styles_test_decoration(text: {lit(key)}, code: {code}, expected: {lit(expected)})'
        elif tag=='font':
            test=f'cl_styles_test_font(text: {lit(key)}, code: {code}, expected: {lit(expected)})'
        elif tag=='font_clear':
            test=f'cl_styles_font_clear({lit(key)})=={code}'
        elif tag in ('columns','column_long'):
            test=f'cl_styles_test_columns(pair: {str(tag=="columns").lower()}, name: {lit(key)}, text: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='trim_policy':
            label,parent=bytes.fromhex(key).split(b'\0')
            test=f'cl_styles_test_policy(tag: {lit(label.hex())}, parent: {lit(parent.hex())}, attrs: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='timeline':
            test=f'cl_styles_test_timeline(name: {lit(key)}, text: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='text_box':
            test=f'cl_styles_test_box(name: {lit(key)}, text: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag in ('literals','portable'):
            test=f'cl_styles_test_choices(portable: {str(tag=="portable").lower()}, name: {lit(key)}, kinds: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag in ('computed','possibilities'):
            test=f'cl_styles_test_computed(name: {lit(key)}, graph: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='branches':
            test=f'cl_styles_test_branches(name: {lit(key)}, nodes: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='template':
            test=f'cl_styles_test_template(parts: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag in ('sides','side_arm'):
            test=f'cl_styles_test_sides(name: {lit(key)}, text: {lit(data)}, force: {str(tag=="side_arm").lower()}, code: {code}, expected: {lit(expected)})'
        elif tag in ('px','line_width'):
            test=f'cl_styles_{tag}({lit(key)})=={code}'
        elif tag in ('measure','type_rows','tokens'):
            op=['measure','type_rows','tokens'].index(tag)
            test=f'cl_styles_test_tokens(op: {op}, key: {lit(key)}, data: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='press':
            test=f'cl_same(a: CL_PRESS_OPACITY_TO, b: {lit(expected)})'
        elif tag=='target':
            test=f'cl_styles_active_target({lit(key)})=={code}'
        elif tag in ('state','row_name','lint','value'):
            mode=['state','row_name','lint','value'].index(tag)
            test=f'cl_styles_test_state(mode: {mode}, state: {lit(key)}, attr: {lit(data)}, code: {code}, expected: {lit(expected)})'
        elif tag=='scheme':
            test=f'cl_styles_scheme({lit(key)})=={str(code=="1").lower()}'
        elif tag in ('atom','short'):
            test=f'cl_styles_test_words(atom: {str(tag=="atom").lower()}, text: {lit(key)}, count: {code}, expected: {lit(expected)})'
        elif tag=='class_store':
            test=f'cl_styles_test_store(input: {lit(data)}, omitted: {code}, expected: {lit(expected)})'
        elif tag=='class_index':
            test=f'cl_styles_test_index(input: {lit(data)}, count: {code}, expected: {lit(expected)})'
        elif tag=='class_check':
            assert int(code)==len(bytes.fromhex(expected))
            test=f'cl_styles_test_declaration(name: {lit(key)}, input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='atom_declare':
            test=f'cl_styles_test_atom_declare(name: {lit(key)}, fields: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_form':
            test=f'cl_styles_test_atom_form(name: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_faces':
            test=f'cl_styles_test_atom_faces(name: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_names':
            test=f'cl_styles_test_atom_names(names: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_scope':
            test=f'cl_styles_test_atom_scope(names: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_finish':
            test=f'cl_styles_test_atom_finish(name: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_style':
            test=f'cl_styles_test_atom_style(key: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_store':
            test=f'cl_styles_test_atom_store(name: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_json':
            test=f'cl_styles_test_atom_json(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='atom_publish':
            test=f'cl_styles_test_atom_publish(input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='atom_paint':
            test=f'cl_styles_test_atom_paint(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='atom_registry':
            test=f'cl_styles_test_atom_registry(names: {lit(key)}, input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='decor_registry':
            test=f'cl_styles_test_decor_registry(input: {lit(data)}, expected: {lit(expected)})'
        elif tag=='decor_json':
            test=f'cl_styles_test_decor_json(selected: {lit(data)}, expected: {lit(expected)})'
        elif tag=='decor_bind':
            test=f'cl_styles_test_decor_bind(tag: {lit(key)}, input: {lit(data)}, status: {code}, expected: {lit(expected)})'
        elif tag=='decor_table':
            test=f'cl_styles_test_decor_table(names: {lit(key)}, input: {lit(data)}, count: {code}, expected: {lit(expected)})'
        elif tag=='paint_batch':
            test=f'cl_styles_test_paint_batch(input: {lit(data)}, stop: {code}, expected: {lit(expected)})'
        elif tag=='paint':
            test=f'cl_styles_test_paint(style: {lit(key)}, name: {lit(data)}, kind: {int(expected[:2],16)}, want: {code}, expected: {lit(expected[2:])})'
        elif tag=='class_cover':
            if bytes.fromhex(key)==b'sheet':
                key=b'scroll'.hex()
            test=f'cl_styles_test_cover(tag: {lit(key)}, input: {lit(data)}, want: {code}, reply: {int(expected,16)})'
        elif tag=='class_merge':
            test=f'cl_styles_test_merge(name: {lit(key)}, input: {lit(data)}, want: {code}, expected: {lit(expected)})'
        elif tag=='class_pairs':
            test=f'cl_styles_test_pairs(input: {lit(data)}, split: {code}, expected: {lit(expected)})'
        elif tag=='class_single':
            test=f'cl_styles_test_single(input: {lit(data)}, expected: {lit(expected)}, cut: {code})'
        elif tag=='class_select':
            test=f'cl_styles_test_select(left: {lit(key)}, input: {lit(data)}, want: {code}, expected: {lit(expected)})'
        elif tag=='absolute':
            test=f'cl_styles_test_absolute(input: {lit(data)}, names: {lit(expected)}, want: {code})'
        elif tag=='class_project':
            test=f'cl_styles_test_projection(name: {lit(key)}, input: {lit(data)}, want: {code}, expected: {lit(expected)})'
        elif tag=='class_defaults':
            test=f'cl_styles_test_defaults(name: {lit(key)}, input: {lit(data)}, want: {code}, split: {lit(expected)})'
        elif tag=='axes':
            test=f'cl_styles_default_axes({lit(data)})=={code}'
        else:
            op=['atoms','decorations','rows','long','trim'].index(tag)
            test=f'cl_styles_test_output(op: {op}, key: {lit(key)}, input: {lit(data)}, code: {code}, expected: {lit(expected)})'
        cases[tag].append('  if not ('+test+'): return false\n')
    return cases


def replay(cases):
    result=(oracle/'replay.lsrk').read_text()
    result+=(oracle/'state_tests.lsrk').read_text()
    result+=(oracle/'border_tests.lsrk').read_text()
    result+=(oracle/'component_tests.lsrk').read_text()
    result+=(oracle/'shorthand_bind_tests.lsrk').read_text()
    result+=(oracle/'style_values_tests.lsrk').read_text()
    result+=(oracle/'token_tests.lsrk').read_text()
    result+=(oracle/'stack_tests.lsrk').read_text()
    result+=(oracle/'binding_tests.lsrk').read_text()
    result+=(oracle/'side_tests.lsrk').read_text()
    result+=(oracle/'template_tests.lsrk').read_text()
    result+=(oracle/'branch_tests.lsrk').read_text()
    result+=(oracle/'computed_tests.lsrk').read_text()
    result+=(oracle/'choice_tests.lsrk').read_text()
    result+=(oracle/'budget_tests.lsrk').read_text()
    result+=(oracle/'math_tests.lsrk').read_text()
    result+=(oracle/'fold_tests.lsrk').read_text()
    result+=(oracle/'fold_request_tests.lsrk').read_text()
    result+=(oracle/'box_tests.lsrk').read_text()
    result+=(oracle/'column_tests.lsrk').read_text()
    result+=(oracle/'class_tests.lsrk').read_text()
    for tag,group in cases.items():
        # Each JSON case also retries every smaller output capacity.
        width=4 if tag in ('atom_json','decor_json') else 16
        for i in range(0,len(group),width):
            result+=f'\npub fn test_cl_styles_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            result+=''.join(group[i:i+width])+'  return true\n'
    return result


def run(*args,log='command',success=True):
    p=subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if success and p.returncode:
        print(p.stdout[:1800])
        sys.exit(f'{log} failed ({p.returncode})')
    return p

if __name__=='__main__':
    initial=identity()
    laser=os.environ['LASER']
    work=Path(tempfile.mkdtemp(prefix='lower-styles.',dir=target))
    os.environ['TMPDIR']=str(work)
    print(work,flush=True)
    committed=(oracle/'vectors.tsv').read_text()
    if sys.argv[1:]==['mutant']:
        (work/'test.lsrk').write_text(prefix_code()+body_code()+replay(tests(committed)))
        sys.exit(run(laser,'test','test.lsrk',success=False).returncode)
    bench=sys.argv[1:]==['bench']
    if sys.argv[1:] and not bench:
        sys.exit('usage: ./check.sh [bench]')
    cmd=['cargo','build','--offline','--locked','--release','-p','contract-lower','-p','contract-syntax','-p','exact-kernel-style','-p','exact-forma','-p','exact-num','-p','exact-plan','-p','serde_json']
    subprocess.run(cmd,cwd=tree,check=True)
    raw=prepare(work)
    assert raw==committed,'Rust vectors changed'
    cases=tests(raw)
    audit_families(sources(src),cases)
    prefix=prefix_code()
    body=body_code()
    source=prefix+body
    (work/'catalog.lsrk').write_text(source)
    (work/'test.lsrk').write_text(source+replay(cases))
    verify=run(laser,'verify','catalog.lsrk','--lean',log='lean').stdout
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run(laser,'build','catalog.lsrk','--release','--lean','--static-lib','libcatalog.a','--emit-abi','abi',log='native')
    if bench:
        os.environ['K_ABI']=str(work/'abi')
        (work/'bench.rs').write_bytes((oracle/'bench.rs').read_bytes())
        paths=[target/'release/deps',*sorted(target.glob('release/build/*/*/out'))]
        deps=[arg for d in paths for arg in ('-L',f'dependency={d}')]
        run('rustc','--edition=2024','-O','-C','panic=abort','bench.rs',*deps,
            '--extern',f'contract_lower={target}/release/libcontract_lower.rlib',
            '-L',work,'-l','static=catalog',log='bench_build')
        print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',log='bench').stdout)
        sys.exit(0)
    from fold_diff import run_fold_diff
    fold_diff=run_fold_diff(work)
    names=instrument(work,oracle)
    compile_driver(work,'generate','-L',work,'-l','static=catalog')
    generated=run('./generate',log='generated').stdout
    print(generated,flush=True)
    samples,invalid=map(int,re.search(r'(\d+) generated cases per entry, (\d+) invalid byte cases',generated).groups())
    assert samples>=1_000_000 and invalid
    skipped=refusals(work,names)
    result=run(laser,'test','test.lsrk',log='tests')
    print(result.stdout,flush=True)
    passed,count=map(int,re.search(r'(\d+)/(\d+) passed',result.stdout).groups())
    assert passed==count and count>0 and '3-arm parity' in result.stdout
    suite=(work/'test.lsrk').read_text().replace('pub fn test_cl_styles_', '@export_abi\npub fn test_cl_styles_')
    (work/'suite.lsrk').write_text(suite)
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',suite,re.M)
    assert len(names)==count
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[arg for name in names for arg in ('--wasm-export','laser_'+name)],log='wasm')
    print(run('node',oracle/'wasm.js',str(count),log='wasm_tests').stdout,flush=True)
    from mutations import seeds
    from faults import exercise
    witnesses=exercise(work,run,laser,prefix,body,replay,cases,seeds)
    print(len(witnesses),'mutations refused',flush=True)
    import platform
    evidence=dict(**initial, rust=run('rustc','--version').stdout.strip(),host=platform.platform(),
                  source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                  vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
                  rung1=dict(commands=['laser verify catalog.lsrk --lean',
                    'laser build catalog.lsrk --release --lean --static-lib libcatalog.a',
                    'laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_test_* (each test)'],
                    approved=approved,residual=total-approved),
                  rung2=dict(commands=[' '.join(cmd),'rustc -O capture.rs (see capture.py)','./capture','./generate',
                    'laser test test.lsrk','node oracle/wasm.js '+str(count),'laser test mutant.lsrk'],
                    tests=passed,wasm_tests=count,generated=samples,invalid_utf8=invalid,skipped_entries_refused=skipped,mutations_refused=len(witnesses),
                    mutation_witnesses=witnesses,fold_diff=fold_diff,
                    vectors={tag:len(v) for tag,v in cases.items()}))
    require_unchanged(initial,src.name)
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

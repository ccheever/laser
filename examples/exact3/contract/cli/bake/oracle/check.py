from stage import stage
from pathlib import Path
from proofs import WRITERS,bind,guard_tests
from concurrent.futures import ThreadPoolExecutor
import collections, json, os, platform, re, shlex, shutil, subprocess, sys
root = Path.cwd()
oracle = root / 'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
cli = tree / 'contract/cli'
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'cli-bake'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
def pin(name, key, repo):
    if 'KPORT' in env:
        return (Path(env['KPORT'])/name).read_text().strip()
    return env.get(key) or subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()
ev = dict(host=platform.platform(), exact3_pin=pin('exact3-pin','EXACT3_PIN',tree),
          compiler_pin=env.get('K_PIN') or env.get('LASER_PIN') or pin('compiler-pin','LASER_PIN',Path(laser).resolve().parent),
          rungs={'1':[], '2':[], '3':[]}, failed_steps=[])
assert env.get('K_PIN',ev['compiler_pin'])==ev['compiler_pin']
def clean(s):
    for p,label in [(work,'WORK'),(target.parent/'cli-bake-fixtures','FIXTURES'),(root,'BAKE'),(root.parent,'CLI'),(tree,'RUST_TREE'),(laser,'LASER'),(target,'CARGO_TARGET_DIR')]:
        s=s.replace(str(p),'$'+label)
    return s
def run(level,name,args,cwd=work,reject=False,allow=False):
    print(name)
    entry=dict(command=clean(shlex.join(map(str,args))),cwd=clean(str(cwd)),name=name)
    ev['rungs'][str(level)].append(entry)
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(proc.stdout)
    out=proc.stdout.decode(errors='replace')
    entry['exit']=proc.returncode
    m=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',out)
    if m: entry.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    m=re.search(r'(\d+)/(\d+) passed \(Native',out)
    if m: entry.update(passed=int(m[1]),tests=int(m[2]))
    if reject=="skip":
        entry['refused']=bool(proc.returncode and "entry="+name.split("_",1)[1]+" case=" in out)
    elif reject:
        entry['refused']=bool(proc.returncode and m and 'FAIL test_cli_' in out)
    if not (entry['refused'] if reject else proc.returncode==0):
        if not allow: ev['failed_steps'].append(name)
        entry['error']=clean(out)[-1800:]
        if not allow: print(entry['error'])
        if not allow: raise SystemExit(1)
    return out

def harness(bench=False):
    args=['cargo','test','--offline','--locked','-p','contract','--lib','--test','it','--no-run','--message-format=json']
    if bench:
        env['CARGO_PROFILE_RELEASE_LTO']='false'
        args=['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json']
    output=run(2,'cargo',args,tree)
    crates={}
    dirs=set()
    for line in output.splitlines():
        if not line.startswith('{'): continue
        obj=json.loads(line)
        for f in obj.get('filenames',[]):
            if f.endswith((".rlib",".so",".dylib")): dirs.add(Path(f).parent)
            if f.endswith(('.rlib','.dylib','.so')): crates[obj['target']['name']]=Path(f)
    src=cli/'src'
    tests=cli/'tests/it'
    pre=''
    for k,path in [('host_pack',oracle/'adapter/facts.rs'),('deps',oracle/'adapter/deps.rs'),('facts',src/'bake/facts.rs'),('activities',src/'activities.rs'),('midi',src/'midi.rs'),('plan',oracle/'adapter/plan.rs')]:
        pre+=f'#[path="{path}"] mod {k};\n'
    for k,name in [('RELEASE','baked_release'),('REFRESH','refreshes')]:
        pre+=(tests/(name+'.rs')).read_text().split('const SRC:')[1].split('"#;')[0].join(['const '+k+':','"#;\n'])
    body=(tests/'midi.rs').read_text().split('fn sent_messages_answer_their_own_fields_only()')[1]
    pre+='fn src(extra: &str) -> String {'+body.split('let src = |extra: &str| {')[1].split('};')[0]+'}\n'
    if bench:
        pre=pre[pre.index('#[path'):]
        pre='\n'.join(line for line in pre.splitlines() if not line.endswith(('mod facts;', 'mod deps;', 'mod host_pack;', 'mod activities;')))+'\n'
        (work/'harvest.rs').write_text(pre+(oracle/'bench.rs').read_text())
    module=(src/'bake/mod.rs').read_text()
    # Expose private state to a read-only probe in a scratch copy.
    staging=work/'bake'
    shutil.copytree(src/'bake',staging,dirs_exist_ok=True)
    pre+=f'#[path="{oracle}/adapter/dimension_loan.rs"] mod dimension_loan;\n'
    pre+=f'#[path="{oracle}/adapter/computed_loan.rs"] mod computed_loan;\n'
    with (staging/'layout.rs').open('a') as f: f.write((oracle/'probe_dimension.rs').read_text())
    with (staging/'layout.rs').open('a') as f: f.write((oracle/'probe_measure.rs').read_text())
    pre+=f'#[path="{oracle}/adapter/fragment_loan.rs"] mod fragment_loan;\n'
    with (staging/'layout.rs').open('a') as f: f.write((oracle/'probe_fragments.rs').read_text())
    pre+=f'#[path="{oracle}/adapter/text_loan.rs"] mod text_loan;\n'
    with (staging/'layout.rs').open('a') as f: f.write((oracle/'probe_text.rs').read_text())
    layout=(src/'bake/layout.rs').read_text()
    i=layout.index('    let leaf_sizing = match node.node_type')
    kind=layout[i:layout.index('    let mut size = [',i)]
    i=layout.index('    if node.node_type == NodeType::Canvas',i)
    canvas=layout[i:layout.index('    let dir = match',i)]
    with (staging/'layout.rs').open('a') as f:
        f.write((oracle/'probe_leaf.rs').read_text().replace('LEAF_KIND',kind).replace('CANVAS_DEFAULT',canvas))
    pre+=f'#[path="{oracle}/adapter/measure_loan.rs"] mod measure_loan;\n'
    with (staging/'mod.rs').open('a') as f: f.write('\npub use layout::probe_measure; pub fn probe_finite(a:&[Value])->Result<(),BakeRunError>{check_finite_args("a",a)}\n')
    pre+=f'#[path="{oracle}/adapter/walk_loan.rs"] mod walk_loan;\n'
    with (staging/'mod.rs').open('a') as f: f.write((oracle/'probe_walk.rs').read_text())
    pre+=f'#[path="{oracle}/adapter/catalog_loan.rs"] mod catalog_loan;\n'
    with (staging/'mod.rs').open('a') as f: f.write((oracle/'probe_catalog.rs').read_text())
    with (staging/'mod.rs').open('a') as f: f.write((oracle/'probe_memo.rs').read_text())
    with (staging/'mod.rs').open('a') as f:
        # Expose the test-only viewport setter verbatim to the standalone harvest.
        start=module.index('    pub(crate) fn set_viewport(')
        f.write('\nimpl BakedSession{\n'+module[start:module.index('    pub(crate) fn set_time(',start)]+'}\n')
        f.write((oracle/'probe_seams.rs').read_text())
        f.write((oracle/'probe_batch.rs').read_text())
    pre+=f'#[path="{oracle}/adapter/batch_loan.rs"] mod batch_loan;\n'
    body=(src/'bake/tree.rs').read_text()
    slot=body[body.index('                    let found = frames'):body.index('                    if let Some((use_idx, Some(fill_arm)))')]
    pre+=f'#[path="{oracle}/adapter/slot_loan.rs"] mod slot_loan;\n'
    with (staging/'mod.rs').open('a') as f:
        f.write((oracle/'probe_slot.rs').read_text().replace('SLOT_LOOKUP',slot))
    region=body[body.index('        match r.kind {',body.index('    fn emit_region(')):body.index('    fn emit_node(')]
    row=body[body.index('        let Some(row_arm)',body.index('    fn emit_list_children(')):body.rindex('}')]
    (work/'frames.rs').write_text((oracle/'probe_frames.rs').read_text().replace('REGION_BODY',region).replace('LIST_BODY',row))
    pre+=f'#[path="{oracle}/adapter/frame_loan.rs"] mod frame_loan; mod frames;\n'
    pre+=f'#[path="{oracle}/adapter/scope_loan.rs"] mod scope_loan;\n'
    with (staging/'mod.rs').open('a') as f: f.write((oracle/'probe_scope.rs').read_text())
    with (staging/'mod.rs').open('a') as f: f.write((oracle/'adapter/resource_loan.rs').read_text()+(oracle/'probe_resource.rs').read_text())
    with (staging/'tree.rs').open('a') as f: f.write((oracle/'probe_tree.rs').read_text())
    with (staging/'mod.rs').open('a') as f:
        f.write('\npub fn probe_tree(p:&Plan,s:&BakedSession)->Vec<u8>{tree::probe(&TreeBuilder::new(p,&s.eval))}\n')
    pre+=f'#[path="{oracle}/adapter/tree_loan.rs"] mod tree_loan;\n'
    for name,prefix in [('DEFAULT_APP','let default_src = '),('FRAMED_APP','let framed_src = '),('PERCENT','fn bake_keeps_the_authored_percentage')]:
        case=module.split(prefix)[1].split('r#"')[1].split('"#')[0]
        pre+='const '+name+':&str=r#"'+case+'"#;\n'
    for k,path in [('bake',staging/'mod.rs'),('bake_lint',src/'bake_lint.rs'),('lint_loan',oracle/'adapter/lint_loan.rs')]:
        pre+=f'#[path="{path}"] mod {k};\n'
    lint=(tests/'lint.rs').read_text()
    scroll=lint.split('fn bake_refuses_a_scroll_that_only_a_row_could_have_bounded_and_did_not')[1]
    for const,chunk in [('SCROLL',scroll.split('let src = ')[1]),('BOUNDED',scroll.split('let src = ')[2]),('HORIZONTAL',scroll.split('fn a_horizontal_scroll')[1].split('let src = ')[1]),('HIDDEN',scroll.split('let hidden = ')[1])]:
        pre+='const '+const+':&str='+chunk.split(';')[0]+';\n'
    pre+='fn press(attrs:&str)->String{'+scroll.split('fn bake_refuses_a_pressable_with_zero_area')[1].split('let src = ')[1].split(';')[0]+'}\n'
    pre+="use plan as bake_loan; use contract::BakeRunError; use exact_plan::{Code,Opcode}; use std::collections::BTreeSet;\n"
    pre+=module[module.index("fn resource_reads_store_dep("):module.index("#[cfg(test)]\nmod tests")]
    pg=module.split("fn bake_dependencies_follow_the_complete_page_key")[1].split('r#"')[1].split('"#')[0]
    demand=module.split('fn page_demand_ends_the_clock_dependent_statement')[1].split('r#"')[1].split('"#')[0]
    pre+='const PAGE:&str=r#"'+pg.replace("{{","{").replace("}}","}")+'"#;\nconst DEMAND:&str=r#"'+demand+'"#;\n'
    if not bench:
        sample=(src/'bake_lint.rs').read_text().replace('use crate::bake::BakedSession;', (oracle/'replay_lint.rs').read_text()).replace('runner: &mut BakedSession,','runner: &mut Replay,')
        (work/'sample_lint.rs').write_text(sample)
        shutil.copyfile(oracle/'generate.rs',work/'generate.rs')
        pre+='mod sample_lint; mod generate;\n'
    if not bench: (work/'harvest.rs').write_text(pre+(oracle/'harvest.rs').read_text()+(oracle/'probe_computed.rs').read_text())
    flags=['--edition=2024','-O','harvest.rs','-o','harvest']
    for name in ['contract','exact_plan','exact_plan_analysis','exact_data_seam','exact_kernel_style','exact_core_eval','exact_core_route','exact_plan_kernel_helpers','exact_layout','exact_layout_grid','exact_layout_block','exact_layout_flex','exact_num']:
        flags+=['--extern',name+'='+str(crates[name])]
    for p in sorted(dirs): flags+=['-L','dependency='+str(p)]
    if bench:
        run(2,'bench_bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','abi/bake.rs','-L','native=.','-l','static=bake','-o','libcli_k.rlib'])
        flags+=['--extern','cli_k=libcli_k.rlib','-C','panic=abort']
    else:
        entries=bind(work,oracle,run)
        flags+=['--extern','cli_k=libprobe.rlib']
    (work/'harvest.args').write_text('\n'.join(flags)+'\n')
    run(2,'compile_oracle',['rustc','@harvest.args'])
    vectors=run(2,'vectors',['./harvest'])
    if bench:
        print(vectors,end='')
        (work/'bench.csv').write_text(vectors)
        return
    if sys.argv[1:]==['capture']: (oracle/'vectors.tsv').write_text(vectors)
    assert vectors==(oracle/'vectors.tsv').read_text()
    ev['vectors']=dict(collections.Counter(x.split('\t')[0] for x in vectors.splitlines()))
    if sys.argv[1:]!=['capture']:
        run(2,'bridge_replay',['./harvest','skip',oracle/'vectors.tsv','0'])
        for index,name in enumerate(entries,1):
            run(2,'skip_'+name,['./harvest','skip',oracle/'vectors.tsv',str(index)],reject="skip")
            run(2,'replace_'+name,['./harvest','skip',oracle/'vectors.tsv',str(index+len(entries))],reject="skip")
            run(2,'substitute_'+name,['./harvest','skip',oracle/'vectors.tsv',str(index+2*len(entries))],reject="skip")
        ev['bypass']={'entries':len(entries), 'refused':sum(bool(row.get('refused')) for row in ev['rungs']['2'])}
        assert ev['bypass']['refused']==3*len(entries)
        timings=run(2,'lint_scale',['./harvest','scale'])
        columns=['buttons','rows','rust_ns','k_ns']
        ev['lint_scale']=[dict(zip(columns,map(int,line.split()))) for line in timings.splitlines()]
        assert [x['buttons'] for x in ev['lint_scale']]==[1000,4000,16000,32000]
        print(ev['lint_scale'])
        count=1000000
        out=run(2,'generated',['./harvest','generate',str(count)])
        ev['generated']={name:int(n) for name,n in re.findall(r'^checked (\w+) (\d+)$',out,re.M)}
        assert set(ev['generated'])==set(entries) and min(ev['generated'].values())>=count
        ev['generator']=next(line for line in out.splitlines() if line.startswith('generated seed'))
        print(ev['generated'])
    return vectors

def lit(s):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(s if s != "-" else ""))+'"'
def replay(vectors):
    tests=[]
    for i,line in enumerate(vectors.splitlines()):
        kind,s,ans=line.split('\t')
        name=WRITERS[kind]
        n=len(ans)//2
        scratch=args=''
        if kind=="text_leaf":
            cap=max(len(s)//2-48,1)
            scratch=f'\tvar marks: FixedArray[u8,{cap}]=fixed_new()\n\tvar glyphs: FixedArray[f32,{cap}]=fixed_new()\n'
            args=', edit marks: marks.as_mut_slice(), edit glyphs: glyphs.as_mut_slice()'
        elif kind=="computed":
            count=len(s)//80
            scratch=f'\tvar nodes: FixedArray[u64,{2*count}]=fixed_new()\n\tvar rows: FixedArray[u32,{4*count}]=fixed_new()\n'
            args=', edit nodes: nodes.as_mut_slice(), edit rows: rows.as_mut_slice()'
        elif kind=="batch":
            count=len(s)//64
            words=len(s)//8
            for key,ty,cap in zip(('ops','kids','nodes','index','edges','roots','actions'),
                                  (32,32,64,64,32,32,64),(8*count,words,2*count,2*count,words,count,count)):
                scratch+=f'\tvar a_{key}: FixedArray[u{ty},{max(cap,1)}]=fixed_new()\n'
                args+=f', edit {key}: a_{key}.as_mut_slice()'
        tests.append(f'''pub fn test_cli_bake_{kind}_{i}() -> bool:
	facets fuel
	let s={lit(s)}
	var d: FixedArray[u8,{n+1}]=fixed_new()
	d[{n}]=99
{scratch}	let got=cli_{name}(s:, edit d: d.as_mut_slice().take_mut({n}){args})
	if got!={n} or d[{n}]!=99: return false
	if not d.as_slice().eq_at(0,{lit(ans)}): return false
''')
        if n: tests.append(f'\tif cli_{name}(s:, edit d: d.as_mut_slice().take_mut({n-1}){args})!=-1: return false\n')
        tests.append('\treturn true\n\n')
    return ''.join(tests)
def main():
    if sys.argv[1:] not in ([],["capture"],["bench"],["group"]): raise SystemExit("use check.sh [capture|bench|group]")
    ev['rustc_version']=run(1,'rustc',['rustc','--version']).strip()
    if sys.argv[1:] not in (['bench'],['capture']):
        from records import verify
        ev['mutation_records']=verify(ev['compiler_pin'])
    snapshots=sorted((root.parents[2]/'base/snapshot').iterdir())
    ev['base']={}
    for path in (root/'vendor/base').glob('*.lsrk'):
        same=[p.name for p in snapshots if (p/path.name).is_file() and (p/path.name).read_bytes()==path.read_bytes()]
        print(path.name,same)
        assert same and same[-1]==snapshots[-1].name
        ev['base'][path.name]=same[-1]
    source=run(1,'join' ,['python3',root/'join.py'])
    stage(root,work)
    shutil.copyfile(root/"view_index.lsrk",work/"view_index.lsrk")
    shutil.copyfile(root/'vendor/base/text.lsrk',work/'text.lsrk')
    (work/'bake.lsrk').write_text(source)
    run(1,'build',[laser,'build','bake.lsrk','--release','--lean','--static-lib','libbake.a','--emit-abi','abi'])
    if sys.argv[1:]==['bench']: return harness(True)
    vectors=harness()
    guards=guard_tests(run)+(oracle/'guards.lsrk').read_text()+(oracle/'index_tests.lsrk').read_text()
    ev['guard_tests']=len(re.findall(r'^pub fn test_cli_',guards,re.M))
    cases=replay(vectors)+guards
    (work/'tests.lsrk').write_text(source+cases)
    run(2,'replay',[laser,'test','tests.lsrk'])
    assert ev['rungs']['2'][-1]['passed']==sum(ev['vectors'].values())+ev['guard_tests']
    if sys.argv[1:]==['capture']: return
    exports=re.findall(r'@export_abi\npub fn (cli_\w+)',source)
    flags=[opt for fn in exports for opt in ['--wasm-export','laser_'+fn]]
    run(1,'wasm',[laser,'build','bake.lsrk','--release','--lean','--target=wasm32',*flags,'-o','bake.wasm'])
    out=run(2,'wasm_replay',['node',oracle/'wasm.js',oracle/'vectors.tsv'])
    assert 'Wasm vectors '+str(len(vectors.splitlines())) in out
    ev['rungs']['2'][-1]['passed']=len(vectors.splitlines())
    def fault(line):
        name,before,after=line.split('\t')
        stage_dir=work
        body=source
        if name in ("catalog","memo","members"):
            # Isolate all imports of the wire module, including those
            # from bake_catalog and bake_memo, in the same fault graph.
            stage_dir=work/("case_"+name)
            stage_dir.mkdir(exist_ok=True)
            stage(root,stage_dir)
            for sibling in ("text.lsrk","view_index.lsrk"):
                shutil.copyfile(work/sibling,stage_dir/sibling)
            path=stage_dir/"bake_wire.lsrk"
            wire=path.read_text()
            assert wire.count(before)==1,before
            path.write_text(wire.replace(before,after))
        else:
            assert source.count(before)==1,before
            body=source.replace(before,after)
        groups={"computed":["computed"],"nan_edge":["lint"],"negative_zero":["lint"],"bare_cr":["facts"],"catalog":["catalog"],"fragments":["fragments"],"members":["members"],"memo":["memo"],"text_leaf":["text_leaf"],"turn":["turn"],"live":["live"],"projection":["projection"],"batch":["batch"],"flags":["flags"],"leases":["leases"],"leaf":["leaf"],"slot":["slot"],"clock_back":["clock"],"clock_local":["clock"],"half_point":["lint"],"fraction":["lint"],
                "list_lint":["lint"],"field_wrap":[],"font_scale":["facts"],"resource":["resource"],"scope":["scope"],"calc_infinite":["dimension"],"dimension":["dimension"],"frames":["frames"],"preorder":["preorder"],"request":["request"],"finite":["finite"],"schedule":["schedule"],"closure":["closure"],"ratio":["measure"],"order_tie":["tree"],"scroll":["lint"],"zero":["lint"],"midi_grant":["facts"],"viewport":["facts"],"page":["page"],"surface":["facts"],"activity_token":["activities"],"sent":["midi"],"page_key":["clock","store","ready"],"clock_seed":["clock"],"readiness":["ready"]}[name]
        path='fault_'+name+'.lsrk'
        (stage_dir/path).write_text(body+replay('\n'.join(x for x in vectors.splitlines() if x.split('\t')[0] in groups)))
        if name=='field_wrap':
            with (work/path).open("a") as out:
                out.write((oracle/'guards.lsrk').read_text())
        run(2,'reject_'+name,[laser,'test',path],cwd=stage_dir,reject=True)
    with ThreadPoolExecutor(max_workers=2) as workers:
        list(workers.map(fault,(oracle/'mutations.tsv').read_text().splitlines()))
    print(ev['vectors'])
    if not sys.argv[1:]:
        from integration import integrate
        integrate(ev,run,root,work,target,cli,clean)
        if ev['failed_steps']: raise SystemExit(1)
try:
    main()
except BaseException:
    if not ev['failed_steps']: ev['failed_steps'].append('check')
    raise
finally:
    if sys.argv[1:]!=['bench']: (root/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

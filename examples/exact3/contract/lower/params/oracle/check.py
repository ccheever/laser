from pathlib import Path
from join import root, library, check_snapshots, stage_services, test_source
import os, platform, subprocess, re, sys, json, hashlib, collections, shutil

env = os.environ
tree = Path(env.get('RUST_TREE', '.')).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/('cl_params_'+sys.argv[1] if __name__=='__main__' and sys.argv[1:] else 'cl_params')
work.mkdir(exist_ok=True, parents=True)
env.setdefault('CL_FIXTURE_ROOT',env.get('TMPDIR') or str(target.parent))
env['TMPDIR']=str(work)
laser=env['LASER']
oracle=root/'oracle'
cmds=[]
def run(label, *args, cwd=None, fail=False):
    cmds.append(' '.join(map(str,args)).replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR')
                .replace(str(oracle),'oracle').replace(laser,'$LASER'))
    result=subprocess.run(args,cwd=cwd or work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(label+'.log')).write_text(result.stdout)
    if result.returncode != int(fail):
        sys.exit(f'{label} exit {result.returncode}\n'+result.stdout[:3000]+result.stdout[-600:])
    return result.stdout

def rust(name,*flags):
    shutil.copyfile(oracle/(name+'.rs'),work/(name+'.rs'))
    deps=[]
    paths={}
    dirs=set()
    for line in (work/'cargo.log').read_text().splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for file in item['filenames']:
            if file.endswith(('.so','.dylib','.rlib')):
                paths[item['target']['name']]=file
                dirs.add(Path(file).parent)
    for directory in sorted(dirs):
        deps.extend(['-L',f'dependency={directory}'])
    for crate in ['contract_lower','contract_syntax','exact_kernel_style','exact_num','exact_forma']:
        deps.extend(['--extern',f'{crate}={paths[crate]}'])
    run(name+'_build','rustc','--edition=2024','-O','-C','panic=abort','-C','lto=thin','-C','embed-bitcode=yes','-C','codegen-units=1',name+'.rs',*deps,*flags,'-o',name)

def run_generated():
    import skip
    calls=skip.instrument(work,oracle/'adapter')
    removed=skip.check_removed(work, oracle/'adapter')
    env['CL_ADAPTER']=str(oracle/'adapter')
    rust('generated','-L','.', '-l','static=params')
    refused=skip.check(work,calls)
    result=run('generated','./generated')
    print(result,flush=True)
    return dict(altered_shared_refused=sorted(skip.altered),altered_result_refused="cl_params_token_name",skips_refused=refused, removed_calls_refused=removed,counts=dict((k,int(n)) for k,n in re.findall(r'^(\w+) (\d+)$',result,re.M)))

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(s))+'"'

def replay(raw,template=None):
    cases=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,*vals=line.split('\t')
        labels={'reads':'s want','call':'s want','helper':'s data _yes want','plan':'s _column _mode want expression bits output','candidates':'names want','columns':'data px flat msg','entries':'data entries want msg','identity':'data _flag a b','tokens':'data msg want','filter':'data want','uses':'data s want','declared':'full kind attrs msg want','resolve':'data name _status _ordinal msg _known','warning':'s _count msg',
                'layout':'s supported msg','template':'data names _ok want','size':'_index value','scale':'s data value','px':'_bits value',
                'range':'_present s _status want why','number':'_tag bits s _status want','shown':'s data value','collision':'data value want','rewrite':'s data value bad','names':'id p token full','motion':'s data _flags value want','found':'s _flags want','row':'s _yes','var':'s data _flags _status _quote value reason notes _owner whole _fb'}[tag].split()
        assert len(labels)==len(vals)
        args=', '.join(k.lstrip('_')+': '+(v if k.startswith('_') else lit(v)) for k,v in zip(labels,vals))
        cases[tag].append('  if not cl_params_test_'+tag+'('+args+'): return false\n')
    body=template if template is not None else test_source()
    for tag,group in cases.items():
        for i in range(0,len(group),8):
            body+=f'\npub fn test_cl_params_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            body+=''.join(group[i:i+8])+'  return true\n'
    return body,{k:len(v) for k,v in cases.items()}

def test_file(label,path,cwd=None,fail=False):
    raw=run(label,laser,'test',path,'--json','--native-timeout-ms','3600000',cwd=cwd,fail=fail)
    report=json.loads(raw)
    entries=report['entries']
    if (report['test_report_version']!=2 or report['entry_errors'] or len(entries)!=1
            or entries[0]['path']!=path or entries[0]['status']!='complete'
            or report['arms']!=['native-o3','native-asan-ubsan','pilot']):
        sys.exit(f'{label} incomplete parity report: {raw[:1000]}')
    tests=entries[0]['tests']
    passed=sum(t['status']=='passed' for t in tests)
    failed=[t['name'] for t in tests if t['status']=='failed']
    if (not tests or passed+len(failed)!=len(tests) or report['passed']!=passed
            or report['failed']!=len(failed) or report['ok']!= (not fail)
            or bool(failed)!=fail or (fail and not any(t.startswith('test_cl_') for t in failed))):
        sys.exit(f'{label} unexpected test results: {raw[:1000]}')
    return passed,len(tests)

def parity(name,src,fail=False):
    (work/(name+'.lsrk')).write_text(src)
    return test_file(name,name+'.lsrk',fail=fail)

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def finish(evidence,code,failures):
    """Complete the Rust checks even if the extra CLI failed."""
    if hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()!=evidence['compiler_sha256']:
        sys.exit('Compiler changed during the check, rerun under one pin')
    log=(work/'integration.log').read_text()
    print(log,flush=True)
    integrated=work/'integration.json'
    if integrated.exists():
        evidence['rung3']=dict(commands=['python3 -B oracle/adapter/run.py'],exit=code,
                               **json.loads(integrated.read_text()))
        rung=evidence['rung3']
        if 'contract-lower' in rung['suites']:
            result=work/'origin.json'
            result.unlink(missing_ok=True)
            rung['commands'].append('python3 -B oracle/adapter/supplement.py --origin')
            origin=subprocess.run(['python3','-B',oracle/'adapter/supplement.py','--origin'],cwd=work)
            rung['origin_exit']=origin.returncode
            if origin.returncode:
                code=code or origin.returncode
                if result.exists():
                    rung['failed_origin']=json.loads(result.read_text())['origin']
            else:
                data=json.loads(result.read_text())['origin']
                assert data['source_sha256']==evidence['source_sha256']
                counts=data.pop('counts')
                rung['suites']['exact-engine-origin']=dict(passed=counts['ok'],ignored=counts.get('ignored',0),
                    failed=0,**{k:v for k,v in data.items() if k!='failed'})
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if code or failures:
        sys.exit('integration exit %d, %d failed mutation checks'%(code,len(failures)))

if __name__=='__main__':
    snapshots=check_snapshots()
    source=library()
    (work/'params.lsrk').write_text(source)
    mode=sys.argv[1:]
    vectors=oracle/'vectors.tsv'
    if mode==['library']:
        print(run('native',laser,'build','params.lsrk','--release','--lean','--static-lib','libparams.a','--emit-abi','abi'))
        sys.exit()
    if mode==['replay']:
        passed,total=parity('parity',source+replay(vectors.read_text())[0])
        print(f'3-arm parity {passed}/{total} passed')
        sys.exit()
    assert mode in [[],['bench'],['harvest'],['generated']]
    run('cargo','cargo','build','--offline','--locked','--release','--message-format=json','-p','contract-lower',
        '-p','contract-syntax','-p','exact-kernel-style','-p','exact-num','-p','exact-forma',cwd=tree)
    from private import prepare
    prepare(tree,work)
    if mode==['generated']:
        run('native',laser,'build','params.lsrk','--release','--lean','--static-lib','libparams.a','--emit-abi','abi')
        run_generated()
        sys.exit()
    rust('vectors')
    raw=run('vectors','./vectors')
    if mode==['harvest']:
        vectors.write_text(raw)
        sys.exit()
    if raw!=vectors.read_text():sys.exit('Rust vectors changed. Inspect vectors.log')
    evidence=dict(base_snapshot=snapshots,host=platform.platform(),rust=run('rustc','rustc','--version').strip(),
        laser=env['K_PIN'],
        exact3=env.get('EXACT3_PIN') or run('pin','git','-C',tree,'rev-parse','HEAD').strip(),
        source_sha256=digest(source),vectors_sha256=digest(raw))
    evidence['compiler_sha256']=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    rust_commands=cmds
    cmds=[]
    lean=run('lean',laser,'verify','params.lsrk','--lean')
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',lean).groups())
    run('native',laser,'build','params.lsrk','--release','--lean','--static-lib','libparams.a','--emit-abi','abi')
    print('Lean',approved,total,flush=True)
    if mode==['bench']:
        rust('bench','-L','.', '-l','static=params')
        if sys.platform=='darwin':
            samples=run('bench','/usr/bin/time','-l','./bench')
            print(samples.split('\n         ')[0].split(' real')[0].rsplit('\n',1)[0])
            print('peak_rss_kib='+str(int(re.search(r'(\d+) +maximum resident set size',samples)[1])//1024))
        else:
            print(run('bench','/usr/bin/time','-f','peak_rss_kib=%M','./bench'))
        sys.exit()
    modules=work/'imports'
    modules.mkdir(exist_ok=True)
    stage_services(modules)
    passed,total_direct=test_file('imports','consumer.lsrk',cwd=modules)
    kp,kt=test_file('linked','kernel.lsrk',cwd=modules)
    passed+=kp
    total_direct+=kt
    print(f'3-arm imports {passed}/{total_direct} passed',flush=True)
    evidence['rung1']=dict(commands=cmds,approved=approved,residual=total-approved,
        sibling_tests=passed,imports_sha256={path.name:hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(modules.glob('*.lsrk'))})
    cmds=rust_commands
    evidence['generated']=run_generated()
    template=test_source()
    evidence['replay_sha256']=digest(template)
    tests,counts=replay(raw,template)
    passed,total=parity('parity',source+tests)
    print(f'3-arm parity {passed}/{total} passed',flush=True)
    # The scratch overlay links only the immutable K library. Mutation
    # and Wasm runs use their own sources and executables.
    (work/'integration.json').unlink(missing_ok=True)
    adapter_log=work/'integration.log'
    with adapter_log.open('w') as log:
        adapter=subprocess.Popen(['python3','-B',oracle/'adapter/run.py'],cwd=work,stdout=log,stderr=subprocess.STDOUT)
    mutations=[('0x01000193','0x01000191'),('pos: n, part: param)\n','pos: n, part: b"x")\n')]
    mutations.extend([
        ('if count>20:', 'if count>=20:'),
        ('x==1.0 or x==2.0 or x==3.0','x==1.0 or x==2.0 or x==3.0 or x==4.0'),
        ('if i>0 and cl_params_ident(s[i-1]):', 'if i>1 and cl_params_ident(s[i-1]):'),
        ('if duplicate: continue','if not duplicate: continue'),
        ('if n!=0: break\n      tuple=', 'if n==0: break\n      tuple='),
        ('meta[0]=slots[at+3]', 'meta[0]=slots[at+3]+1'),
        ('if domain==3: continue', 'if domain==4: continue'),
        ('if rows[4*j+1]==id:', 'if rows[4*j+1]!=id:'),
        ("block names no param", "block names one param"),
        ('if present[i]==1:', 'if present[i]==0:'),
        ('rows[n+2]=at\n    at=at+token', 'rows[n+2]=at+1\n    at=at+token'),
        ('if cl_same(a: kind, b: b"duration")', 'if cl_same(a: kind, b: b"delay")'),
        ('if merged and not params and', 'if merged and params and'),
        ('let hidden=p.value-p.key>=6', 'let hidden=p.value-p.key>=8'),
        ('if marks[i]!=1: continue','if marks[i]!=1: return CL_NONE'),
        ('if k==CL_NONE:\n    pos=cl_params_label','if k!=CL_NONE:\n    pos=cl_params_label'),
        ('x>0.0 and value[0]', 'x>=0.0 and value[0]'),
        ('if select!=(options.end!=0):','if select==(options.end!=0):'),
        ('if first.start==0 or second.start!=0:', 'if first.start==0 and second.start!=0:'),
        ('key.len-start.len>end:', 'key.len-start.len>=end:'),
        ('if count==2: return cl_put', 'if count==3: return cl_put'),
        ('b"min-height"', 'b"min-Height"'),

        ('if not cl_same(a: old, b: file):','if cl_same(a: old, b: file):'),
        ('if size>best.value-best.key:', 'if size<best.value-best.key:'),
        ('if text[i-1]==35 or','if text[i-1]==36 or'),
        ('part: names.tail(p.value).take(p.end-p.value))\n      pos=end','part: b"wrong")\n      pos=end'),
        ('if not dot or','if dot or'),
        ('b"-timing-function"', 'b"-timed-function"'),
        ('if hole and next==s.len:', 'if hole and next!=s.len:'),
        ('if call.kind>1 or call.next!=s.len:', 'if call.kind>0 or call.next!=s.len:'),
        ('if call.kind<2 and cl_var_tokens_host_property', 'if call.kind>2 and cl_var_tokens_host_property'),
        ('b"exact-keyboard-inset-bottom"', 'b"exact-keyboard-inset-top"'),
        ('if row==8: return 99990','if row==8: return 99980'),
        ('if entry.end!=0: return 0','if entry.end==0: return 0'),
        ('part: b"px")\n','part: b"pt")\n'),
        ('pos: formatted.end, part: b"px"', 'pos: formatted.end, part: b"pt"'),
        ('f64_from_bits(lo.bits)<=','f64_from_bits(lo.bits)<'),
        ('result[0]=value.bits','result[0]=value.bits^1'),
        ('value[0]<0x7ff0000000000000','value[0]<0x7fefffffffffffff'),
        ('domain: 1, id: first, edit slots:', 'domain: 1, id:, edit slots:'),
        ('needle: CL_PARAMS_PREFIX, start: i+6)>=0:', 'needle: CL_PARAMS_PREFIX, start: i+6)<0:'),
    ])
    # A seed tests one behavior. Keep the original assertions and the
    # corresponding Rust vectors on all three engines.
    groups='names names candidates declared var columns columns resolve resolve entries entries identity tokens filter filter filter uses declared declared declared resolve template warning layout collision shown found rewrite motion row var var var var scale scale scale px range number declared resolve shown'.split()
    for before,after in [
            ('if column==4:\n      n=cl_params_size', 'if column==4 and row<5:\n      n=cl_params_size'),
            ('if depth!=0 or (c!=44', 'if depth!=0 or (c==44'),
            ('lower: b"clamp"', 'lower: b"clampx"'),
            ('rows[n+2]=pos\n      if shadow:', 'rows[n+2]=pos+1\n      if shadow:'),
            ('let size=cl_scale_px(bits: replies[i]', 'let size=cl_scale_px(bits: replies[i]^0x80000000')]:
        groups.append('plan')
        mutations.append((before,after))
    groups.extend(['reads','call','helper'])
    mutations.extend([
        ('if at-start<6 or not text.eq_at(start, CL_PARAMS_PREFIX)', 'if at-start<=6 or not text.eq_at(start, CL_PARAMS_PREFIX)'),
        ('call[end]!=44 and call[end]!=41','call[end]!=44 and call[end]!=42'),
        ('if kind==2: return 1\n  if base_find(s: value', 'if kind==1: return 1\n  if base_find(s: value'),
    ])
    for before,after in [
        ('result[i]=site\n', 'result[i]=0\n'),
        ('return cl_file_token_kinds(attr:,', 'return cl_file_token_kinds(attr: b"font",'),
        ('ids[i]=cl_file_literal_find(', 'ids[i]=1+cl_file_literal_find('),
        ('bodies[i]=attr.value', 'bodies[i]=attr.body'),
        ('rows[i+1]=n\n  return count', 'rows[i+1]=0\n  return count'),
        ('parts[i]=2', 'parts[i]=1'),
        ('sites[4*i+2]=site.component', 'sites[4*i+2]=0'),
        ('return job.size', 'return 0'),
        ('return cl_scale_lookup(batch:, generation: 1', 'return cl_scale_lookup(batch:, generation: 2'),
        ('if mode==0: return cl_scale_distinct', 'if mode==2: return cl_scale_distinct'),
        ('marks[key]=1\n        owner=CL_NONE', 'marks[key]=0\n        owner=CL_NONE'),
        ('return cl_params_resolver_resolve(data:, slots:, name:, edit meta:, edit dst:)', 'return 1'),
        (' and cl_params_resolver_names_a_param(data:, slots:, name:)', ' and false'),
        ('let from_design=cl_params_folds(identity:', 'let from_design=not cl_params_folds(identity:'),
        ('if at==0 and bounded:', 'if at!=0 and bounded:'),
        ('rows[6]=decl.package','rows[6]=decl.root'),
        ('rows[r]=3\n    rows[r+1]=n','rows[r]=2\n    rows[r+1]=n'),
        ('defaults[id]=as_u8(spec.from_design)', 'defaults[id]=as_u8(not spec.from_design)'),
        ('owners[4*i+1]=row.spec.declaration.param', 'owners[4*i+1]=0'),
        ('folded: reply==1','folded: reply==2'),
        ('order[i]=errors.at(i).message','order[i]=i'),
        ('return 0x100000000|as_u64(answer.bits)','return as_u64(answer.bits)'),
        ('var list=ks_shadow_link(kind: tag-1', 'var list=ks_shadow_link(kind: 1'),
        ('as_u32(ks_scale_column(column:,', 'as_u32(ks_scale_column(column: 0,'),
        ('if n!=0: list=ks_shadow_link','if n==0: list=ks_shadow_link'),
        ('ranges[4*i+2]=css','ranges[4*i+2]=name'),
        ('kinds[i]=kind\n        n=n+1','kinds[i]=0\n        n=n+1'),
        ('coords[start]=rows.read_u32_le(p+28)','coords[start]=0'),
        ('if rows[mid]==found: return mid','if rows[mid]==found: return CL_NONE'),
        ('values[i]=p\n    p=rows.read_u32_le(p)','values[i]=0\n    p=rows.read_u32_le(p)'),
        ('if cl_motion_is_row(name:):\n      let id=cl_syntax_visit(', 'if not cl_motion_is_row(name:):\n      let id=cl_syntax_visit('),
        ('if action==3: i=i+1','if action==2: i=i+1'),
        ('if status==1:\n      if replacement==', 'if status==3:\n      if replacement=='),
        ('if first: flags=flags|2','if first: flags=flags|1'),
        ('params[n+1]=param.index','params[n+1]=0'),
        ('plan[index+2]=i','plan[index+2]=0'),
        ('job[5]=as_u32(row.designed)','job[5]=0'),
        ('style: style==1, mentions:', 'style: style==0, mentions:'),
        ('owners[i]=visits.at(checked).scope','owners[i]=0'),
        ('inherited&edge&1','inherited|edge|1'),
        ('if state.merged==CL_NONE: return 2','if state.merged==CL_NONE: return 1'),
        ('order[n]=row.node','order[n]=n')]:
        groups.append('shared')
        mutations.append((before,after))
    assert len(groups)==len(mutations)
    failures=[]
    def run_fault(i):
        before,after=mutations[i]
        assert before in source
        tag=groups[i]
        subset=''.join(line for line in raw.splitlines(True) if line.startswith(tag+'\t'))
        if tag=='shared': subset=raw  # Keep all fixed comparisons for the cross-row service guards.
        assert subset
        try:
            parity('mut'+str(i),source.replace(before,after,1)+replay(subset,template)[0],True)
        except SystemExit as err:
            failures.append(str(err))
            print(err,flush=True)
        print('seed',i,tag,'checked',flush=True)
    # Each input, output and compiler report is named by the mutation.
    # Keep two processes available for the concurrent Cargo adapter.
    from concurrent.futures import ThreadPoolExecutor
    workers=int(env.get('CL_PARAMS_TEST_JOBS','1'))
    assert workers in (1,2)
    with ThreadPoolExecutor(max_workers=workers) as pool:
        list(pool.map(run_fault,range(len(mutations))))
    exports=re.findall(r'^pub fn (test_cl_\w+)\(',tests,re.M)
    assert len(exports)==total
    (work/'suite.lsrk').write_text(source+tests.replace('pub fn test_cl_','@export_abi\npub fn test_cl_'))
    wasm=run('wasm',laser,'build','suite.lsrk','--release','--lean','--target=wasm32',
        *[v for fn in exports for v in ['--wasm-export','laser_'+fn]])
    print(run('node','node',oracle/'wasm.js',str(total)))
    wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
    evidence['rung2']=dict(wasm_approved=wa,wasm_residual=wt-wa,mutation_groups=groups,commands=cmds,tests=passed,vectors=counts,mutations_refused=len(mutations)-len(failures),failures=failures,wasm_tests=total)
    code=adapter.wait()
    finish(evidence,code,failures)

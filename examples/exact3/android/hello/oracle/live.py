# Cargo builds the linked Core fixtures and supplies the same plan and
# link dependencies to the original build script and the adapter.
records=run(2,'cargo','test','--offline','--locked','-p','exact-core-products',
            '--test','selection','--no-run','--message-format=json',cwd=rust)
deps=work/'deps'
if deps.exists(): shutil.rmtree(deps)
deps.mkdir()
libs={}
for row in map(json.loads,records.splitlines()):
    if row['reason']=='build-script-executed' and 'core-products' in row['package_id']:
        fixtures=P(row['out_dir'])
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.dylib','.so')):
            if f.endswith('.rlib'): libs[row['target']['name']]=f
            link=deps/P(f).name
            if not link.exists(): link.symlink_to(f)
original=['exact_core_link','exact_plan','exact_core_plan','sha2']
compile_rs(rust/'android/hello/build.rs',libs,original,'build_reference',extra=['-Copt-level=0'])
adapter=(root/'oracle/adapter/build.rs').read_text()
(work/'build_adapter.rs').write_text(adapter+'\nfn main() -> Result<(), Box<dyn std::error::Error>> { run() }\n')
compile_rs(work/'build_adapter.rs',libs,['exact_core_link','exact_plan'],'build_adapter',extra=['-Copt-level=0'])
env.update(CARGO_CFG_TARGET_OS='android',OUT_DIR=str(work))
link=work/'links.rs'
bad=work/'broken.bin'
bad.write_bytes(b'bad plan')
outcomes={}
plans=sorted(fixtures.glob('*.plan'))
assert plans and (fixtures/'hello.plan') in plans
for path in plans+[bad]:
    env['EXACT_ANDROID_PLAN']=str(path)
    results=[]
    for binary in ('build_reference','build_adapter'):
        link.unlink(missing_ok=True)
        result=subprocess.run([work/binary],cwd=work,capture_output=True)
        results.append((result.returncode,result.stdout,result.stderr,
                        link.read_bytes() if link.exists() else None))
    if results[0]!=results[1]: raise SystemExit(f'{path.name}: {str(results)[:1600]}')
    code,stdout,stderr,links=results[0]
    if code==0: assert links
    else: assert code==1 and b'Error:' in stderr and links is None
    outcomes[path.name]=[code,len(links or b'')]
assert outcomes['hello.plan'][0]==0 and outcomes['broken.bin'][0]==1
ev['outcomes']=outcomes
ev['matched']=len(outcomes)
ev['admitted']=sum(v[0]==0 for v in outcomes.values())
ev['refused']=ev['matched']-ev['admitted']
print('matched',ev['matched'],'real build inputs')
(root/'live.json').write_text(json.dumps(ev,indent=2)+'\n')

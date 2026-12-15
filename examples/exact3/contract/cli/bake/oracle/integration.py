from pathlib import Path
import os,re
def integrate(ev,run,root,work,target,cli,stock=True):
    helper=root.parent/'oracle/adapter'
    fixtures=target.parent/'cli-bake-fixtures'
    fixtures.mkdir(exist_ok=True)
    env=os.environ
    env.update(TMPDIR=str(fixtures),CARGO_TARGET_DIR=str(work/'tree/target'))
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    def suite(name):
        out=run(3,name,cmd,work/'tree',allow=True)
        result=ev['rungs']['3'][-1]
        parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',out,maxsplit=1,flags=re.M)
        for key,text in zip(['contract','exact-agent-mcp'],parts):
            counts=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M)
            result[key]=dict(zip(['passed','failed','ignored'],[sum(map(int,col)) for col in zip(*counts)]))
        result['failures']=re.findall(r'^test (.*?) \.\.\. FAILED$',out,re.M)
        passed=set(re.findall(r'^test (\S+) \.\.\. ok$',out,re.M))
        for module in ['midi','baked_release','refreshes','bake::tests']:
            path=cli/('src/bake/mod.rs' if module=='bake::tests' else f'tests/it/{module}.rs')
            expected={module+'::'+n for n in re.findall(r'#\[test\]\s*fn (\w+)\(',path.read_text())}
            assert expected and expected<=passed.union(result['failures']),(module,expected-passed)
            result[module]=dict(passed=len(expected&passed),failed=len(expected-passed))
        assert result['exact-agent-mcp']['passed']>0
        print(result)
    if stock:
        run(3,'stock',['python3',helper/'integrate.py','stock','bake'])
        suite('reference')
    run(3,'bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                      'abi/bake.rs','-L','native=.','-l','static=bake','-o','libcli_k.rlib'])
    run(3,'install',['python3',root/'oracle/adapter/install.py'])
    env.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper/'compiler.py'),
               RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
    suite('adapter')

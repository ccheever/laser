# Keep this companion test out of the stock suite. Its only purpose is
# to replay fixtures that never pass through the conformance driver.
helpers=[here/'vendor/api'/f'{name}.lsrk' for name in ['bytes','api','batch','utf8']]
helpers+=[here/'vendor/memory'/f'{name}.lsrk' for name in ['types','registry','reads','writes']]
helpers.append(here/'oracle/memory.lsrk')
(s/'fixture.lsrk').write_text('\n'.join(f.read_text() for f in helpers))
run(laser,'build','fixture.lsrk','--release','--lean','--emit-abi','fixture')
run('clang','-std=c11','-O3','-ffp-contract=off','-c','fixture/fixture.c','-o','fixture.o')
os.environ['SC_FIXTURE_ABI']=str(s/'fixture/fixture.rs')
os.environ['SC_REFERENCE_ADAPTER']=str(adapter/'reference.rs')
unit=(src/'tests.rs').read_text()
start=unit.index('#[test]\nfn engine_uses_the_store_interface')
case=unit[start:unit.index('#[test]',start+1)]
test=src.parent/'tests/lane_memory.rs'
test.write_text((adapter/'memory.rs').read_text()+'\n'+case)
try:
    output=run('cargo','rustc','--offline','--locked','--release','--message-format=json','-p','exact-store-conformance',
               '--test','lane_memory','--','-C','link-arg='+str(s/'fixture.o'),cwd=work)
    binary=next(obj['executable'] for obj in map(json.loads,output.splitlines()) if obj.get('executable') and obj['target']['name']=='lane_memory')
    log=run(binary,cwd=work)
    (s/'memory.log').write_text(log)
    passed,ignored=map(int,re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log).groups())
    assert passed and not ignored
    evidence['rung3']['memory_fixture']=dict(passed=passed,ignored=ignored)
finally:
    test.unlink()

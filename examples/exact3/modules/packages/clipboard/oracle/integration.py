from adapter.overlay import install
import hashlib,re,shutil

def integrate(source,crate,work,body,cargo):
    def passed(log):
        return sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    def counts(log):
        results=re.findall(r'test result: ok[.] (\d+) passed; 0 failed; (\d+) ignored',log)
        return dict(passed=sum(int(p) for p,_ in results),ignored=sum(int(i) for _,i in results))
    tests={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (source/'src').glob('*tests.rs')}
    assert tests
    shutil.rmtree(crate/'examples',ignore_errors=True)
    # The two borrowed-cap tests both delete the same PID-scoped directory.
    stock=cargo("test","--lib","--","--test-threads=1")
    print("Stock",counts(stock),flush=True)
    install(crate,work,body)
    for name,digest in tests.items():
        assert hashlib.sha256((crate/'src'/name).read_bytes()).hexdigest()==digest
    adapted=cargo("test","--","--test-threads=1")
    assert passed(stock)==passed(adapted) and passed(stock) and counts(stock)==counts(adapted)
    print("Adapter",counts(adapted),flush=True)
    registry=cargo("test",pkg="exact-module-registry")
    assert counts(registry)["passed"]>0
    print("Registry",counts(registry),flush=True)
    return dict(test_sha256=tests,stock=counts(stock),adapter=counts(adapted),cases=passed(adapted),dependent=counts(registry))

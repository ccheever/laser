import json, os, re
from integrate import HERE, OUT, scratch
from workspace import suite

def harvest():
    work,path=scratch("leaf_harvest")
    text=path.read_text()
    for a,b in [("set_measured_leaf","original_post"),("replace_measured_leaf_local","original_local"),("answer","original_answer"),("intrinsic_space","original_intrinsic"),
                ("apply_block_offer","original_offer"),("measure_leaf_cached","original_cached")]:
        text=text.replace("fn "+a+"(","fn "+b+"(",1)
    text+="\n"+(HERE/"codec.rs").read_text()+"\n"+(HERE/"trace.rs").read_text()
    # Record the fixed source's calls without replacing their implementation.
    from workspace import method
    text=method(text,"measure","let result=(||{","""})();
    let mut w=vec![1,opt(known[0]),opt(known[1])];
    w.extend(metrics(*self));
    trace(&w,&reply(result)[..if result.is_ok(){11}else{1}]);
    result""",start=text.index("impl MeasureLeaf for LeafMetrics"))
    path.write_text(text+"\n"+(HERE/"extra.rs").read_text()+"\n"+(HERE/"refusals.rs").read_text())
    log=OUT/"leaf.tsv"
    log.write_text("")
    counts=observe(work,log)
    rows=[]
    tests=set()
    for line in log.read_text().splitlines():
        test,w,d=line.split("\t")
        tests.add(test)
        rows.append((json.loads(w),json.loads(d)))
    fixtures=set(re.findall(r"#\[test\]\s+fn (\w+)",(work/"layout/api/tests/leaf.rs").read_text()))
    assert fixtures<=tests,fixtures-tests
    counts.update(fixtures=len(fixtures),calls=len(rows))
    return rows,counts

def observe(work,log):
    import subprocess
    cmd=["cargo","test","--offline","--locked","-p","exact-layout","--test","leaf","--lib","--","--test-threads=1"]
    env={**os.environ,"LEAF_LOG":str(log),"CARGO_TARGET_DIR":str(OUT/"observed")}
    p=subprocess.run(cmd,cwd=work,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (OUT/"observed.log").write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3500:])
        p.check_returncode()
    passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",p.stdout)))
    return dict(command=" ".join(cmd),passed=passed)

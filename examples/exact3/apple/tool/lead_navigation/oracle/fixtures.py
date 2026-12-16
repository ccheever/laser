"""Run the original directory and compilation cases with deterministic names."""
from stock import *
import shutil
from fields import lines,src,tests


def harvest():
    env=setup()
    for key in ("EXACT_HOURLY_SHARED_PRODUCTS","EXACT_HOURLY_PRODUCTS"):
        env.pop(key,None)
    folder=tree/"apple/tool/examples/navigation_fixtures"
    folder.mkdir(exist_ok=True,parents=True)
    for name in ("late_scroll.contract",):
        shutil.copyfile(src/name,folder/Path(name).name)
    s=lines(src/"late_scroll.rs")
    nav=lines(tests/"navigation.rs")
    # No sockets are needed to test origin substitution. Bind the two
    # distinct input origins explicitly for repeatable recordings.
    body=s(23,78)+s(146,156)+s(204,204)
    body+=s(207,225).replace("&a.origin","a").replace("&b.origin","b").replace("&server.origin","server")
    body=body.replace("let first_name", 'let (a,b)=("http://127.0.0.1:32123","http://127.0.0.1:49300"); let first_name')
    body+=s(228,241)+s(383,393)
    for num in [394,395,399,401]:
        call=s(num,num)
        body+=call.replace("compile(","compile(observe(").replace(").unwrap",")).unwrap")
        if num==395:body+=s(396,398)
        if num==399:body+=s(400,400)
    body+=s(402,402)
    main=(here/"fixtures.rs").read_text().replace("// FIXTURES",body)
    main=main.replace("// INVOCATION",s(16,20).replace("std::process::id()","41"))
    main=main.replace("// HEADERS",nav(239,246))
    (folder/"main.rs").write_text(main)
    cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","navigation_fixtures"]
    with (work/"fixture-build.log").open("w") as log:
        result=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
    rows=[json.loads(line) for line in result.splitlines()]
    assert sum(row[0]=="header" for row in rows)==12
    assert sum(row[0]=="compile" for row in rows)==6
    (work/"fixtures.jsonl").write_text(result)
    print([row[0] for row in rows])


if __name__=="__main__":harvest()

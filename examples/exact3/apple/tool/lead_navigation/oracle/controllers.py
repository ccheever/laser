"""Original controller, held-press, heading, tab and padding input loops."""
from stock import *
import shutil
import re
import tempfile
from fields import lines,src,tests
from hashlib import sha256


def stage(folder):
    folder.mkdir(exist_ok=True,parents=True)
    views=root/"selection/oracle/adapter/views.rs"
    (folder/"views.rs").write_text(views.read_text().split("// cp_ancestor_nodes")[0])
    shutil.copyfile(root/"vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs",folder/"tables.rs")
    for f in ["heading.contract","window_padding.contract"]:
        shutil.copyfile(src/f,folder/f)
    s=lines(tests/"navigation.rs")
    header=(here/"phase.rs").read_text().split("fn strings(")[0]
    header=header.replace("    use super::*;",'''    use super::*;
    pub(super) fn build_app(o:Options,name:&str)->Result<Product>{
        build_app_from(o,name,&root().join("apps").join(name).join("app.contract"))
    }''')
    support=lines(tree/"session/ios/tests/support/shard_list.rs")
    header+=(here/"shards.rs").read_text().replace("// RETAIN",support(16,16)+support(35,35))
    end="\nOk(()) }\n"
    code=s(38,38)+s(40,66)+s(69,109)+"}}"+end
    code+=s(138,138)+s(140,148)+s(151,159)+s(165,196)+"}"+end
    code+=s(308,308)+s(310,310)+s(312,322)+"}"+end
    code+=s(427,427)+s(429,437)+s(439,439)+s(441,451)+"}"+end
    code+=s(699,705)+s(709,713)+") }\n"+s(752,759)+")?; }"+end
    code+=s(805,813).replace(", |row| {",") }\n")
    code+=s(829,832)+s(834,834)+s(836,845)+s(847,858)+"}"+end
    code=code.replace("named_for_automation","named").replace("fresh_named","named")
    code=code.replace('../../../scene/tables/scene.json','../../../../scene/tables/scene.json').replace('include_str!("navigation/','include_str!("')
    main=(here/"controllers.rs").read_text()
    for key,value in [("CASES",code),("LAUNCH",s(300,300)),("NAV PLAN",s(18,27)),("HELD PLAN",s(31,33)),("TAB PLAN",s(481,483))]:
        main=main.replace("// "+key,value)
    (folder/"main.rs").write_text(header+main)


def harvest():
    env=setup()
    stage(tree/"apple/tool/examples/nav_controllers")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        listing=re.findall(r"Running tests/navigation.rs \((.+)\)",(work/"navigation-stock.log").read_text())
        assert len(listing)==1 and Path(listing[0]).is_relative_to(work)
        env.update(NAV_LIST=listing[0],NAV_SCRATCH=tmp)
        base=Path(tmp)
        for name in ("apple","apps"):
            (base/name).symlink_to(tree/name,target_is_directory=True)
        cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","nav_controllers"]
        with (work/"controllers-build.log").open("w") as log:
            result=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
        rows=[json.loads(line) for line in result.splitlines()]
        counts={key:sum(r[0]==key for r in rows) for key in set(r[0] for r in rows)}
        print(counts)
        sources=[sha256((base/f"source-{i}.contract").read_bytes()).hexdigest() for i in range(counts["build"])]
        (work/"controllers.jsonl").write_text(result)
        (work/"controller-sources.json").write_text(json.dumps(sources,indent=2)+"\n")


if __name__=="__main__":harvest()

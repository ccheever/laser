"""Compile the original field input loops. Stop each walk at the observation boundary."""
from collections import Counter
import json
from hashlib import sha256
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from fixture import setup,tree,work

here=Path(__file__).resolve().parent
tests=Path(os.environ["RUST_TREE"])/"apple/tool/tests"
src=tests/"navigation"


def lines(path):
    text=path.read_text().splitlines(keepends=True)
    return lambda start,end:"".join(text[start-1:end])


def cases(file,code,extra=""):
    text=file.read_text()
    names=re.findall(r'#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(',text)
    assert len(names)==(7 if file.stem=="field_lifetime" else 10)
    code=re.sub(r'^#\[(?:ignore[^\n]*|test)\]\n','',code,flags=re.M)
    code=re.sub(r'let mut (findings|failures) = Vec::new\(\);',r'let mut \1:Vec<String> = Vec::new();',code)
    assert code.count("walk_capturing(")==text.count("walk_capturing(")
    code+='\npub(super) fn record_cases()->Result<()> {\n'+extra
    for name in names:
        call=name+"()"+("" if name.startswith("rotation_route_") else "?")
        code+=f'    emit(json!(["case","{name}"])); {call};\n'
    return code+'    Ok(())\n}\n'


def lifetime():
    file=src/"field_lifetime.rs"
    s=lines(file)
    end="\nOk(()) }\n"
    close="}\nOk(()) })\n}\n"
    code=s(1,266)+s(268,293)+end+s(340,392)+end+s(460,540)+end+s(651,676)+end
    code+=s(715,798)+close+s(838,862)+close+s(899,949)+close
    code+=s(993,1034)+"}}"+end+s(1054,1089)+"}"+end
    code+=s(1113,1158)+"}}}"+end+s(1211,1224)+"}}"+end
    code+=s(1256,1290)+s(1327,1332)+"}"+end+s(1345,1369)+"}}"+end
    return cases(file,code)


def secure():
    file=src/"secure_completions.rs"
    s=lines(file)
    code="".join(s(i,j)+"\nOk(()) }\n" for i,j in [(1,82),(153,178),(213,234)])
    assert code.count("walk_capturing(")==file.read_text().count("walk_capturing(")
    return code


def turn():
    file=src/"field_turn.rs"
    s=lines(file)
    end="\nOk(()) }\n"
    code=s(1,3)+s(18,62)+"}}"+end+s(117,128)+"}}}"+end+s(187,290)+"}}"+end
    code+=s(332,383)+"record_plan(&plan);\n"+s(384,427)+s(572,573)+s(575,666)+"result?;\n"
    code+=s(717,725)+s(734,743)+s(753,771)+s(777,777)+s(779,833)+s(874,876)
    code+=s(878,918)+s(941,942)+s(944,983)+s(992,1031)+s(1072,1114)
    code+="}}\n"+s(1177,1226).replace("        assert!(exact_apple_tool::selection::reports(&plan));",
                                       "        record_plan(&plan);\n        assert!(exact_apple_tool::selection::reports(&plan));")
    code=code.replace("    assert!(exact_apple_tool::selection::reports(&vector));",
                      "    record_plan(&vector);\n    assert!(exact_apple_tool::selection::reports(&vector));")
    code+=s(1263,1321)+s(1332,1348).replace("exact_apple_tool::","crate::")+s(1462,1472)
    return cases(file,code,"    field_lifetime::record_cases()?;\n")


def stage(folder):
    folder.mkdir(parents=True,exist_ok=True)
    s=lines(tests/"navigation_phase.rs")
    main=(here/"fields.rs").read_text().replace("// FIXTURES",s(48,51)+s(63,80)).replace("// ARGS",s(202,213))
    (folder/"main.rs").write_text(main)
    (folder/"field_turn.rs").write_text(turn())
    (folder/"field_lifetime.rs").write_text(lifetime())
    (folder/"secure_completions.rs").write_text(secure())
    views=here.parents[1]/"selection/oracle/adapter/views.rs"
    (folder/"views.rs").write_text(views.read_text().split("// cp_ancestor_nodes")[0])
    for file in src.glob("*.contract"):shutil.copyfile(file,folder/file.name)


def harvest():
    env=setup()
    stage(tree/"apple/tool/examples/forms_fields")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        env["FORMS_SCRATCH"]=tmp
        base=Path(tmp)
        (base/"apps/hello").mkdir(parents=True)
        shutil.copyfile(tree/"apps/hello/app.json",base/"apps/hello/app.json")
        cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","forms_fields"]
        with (work/"fields-build.log").open("w") as log:
            result=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
        rows=[json.loads(s) for s in result.splitlines()]
        counts=Counter(row[0] for row in rows)
        assert counts["case"]==17
        sources=[sha256((base/f"source-{i}.contract").read_bytes()).hexdigest() for i in range(counts["build"])]
        (work/"fields.jsonl").write_text(result)
        (work/"field-sources.json").write_text(json.dumps(sources,indent=2)+"\n")
        print(counts,len(set(sources)),"distinct sources")


if __name__=="__main__":
    harvest()

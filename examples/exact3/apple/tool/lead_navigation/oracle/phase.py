"""Keep the original test loops through each launch. Omit all device observations."""
from collections import Counter
from hashlib import sha256
import re
import shutil
import tempfile
from stock import *
from fields import lines,src,tests


def stage(folder):
    folder.mkdir(parents=True,exist_ok=True)
    for path in src.glob("*.contract"):
        shutil.copyfile(path,folder/path.name)
    s=lines(tests/"navigation_phase.rs")
    main=(here/"phase.rs").read_text()
    for key,value in {
        "APPEARANCE":s(555,561).replace("exact_apple_tool::","crate::"),
        "FIXTURES":s(48,51)+s(63,80),
        "WALK":s(146,178).replace("device.screenshot(name)","Ok(PathBuf::from(name))"),
        "ARGS":s(202,213),
        "FRAME":s(218,220)+s(244,244)
    }.items():
        assert main.count("// "+key)==1
        main=main.replace("// "+key,value)
    import matrix
    main=main.replace("    painted_repairs::cases()", "    painted_repairs::cases()?;\n    matrix()")
    main=main.replace("    (source.matches(anchor).count() == 1)", """    let result = (source.matches(anchor).count() == 1)""")
    main=main.replace('attributes}"), 1))','attributes}"), 1));\n    emit(json!(["anchor",source,anchor,attributes,result]));\n    result')
    views=root/"selection/oracle/adapter/views.rs"
    (folder/"views.rs").write_text(views.read_text().split("// cp_ancestor_nodes")[0])
    support=lines(tree/"session/ios/tests/support/shard_list.rs")
    main+=(here/"shards.rs").read_text().replace("// RETAIN",support(16,16)+support(35,35))
    (folder/"main.rs").write_text(main+"\nmod views;\nuse exact_engine_api::*;\n"+matrix.module())
    def body(name):
        return lines(src/(name+".rs"))
    def save(name,code,children=()):
        path=src/(name+".rs")
        text=path.read_text()
        names=re.findall(r'#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(',text)
        assert names and len(names)==text.count("#[test]")
        for op in ("build_app_from","walk","walk_capturing","paint_walk","walk_with_capture"):
            pattern=r'\b'+op+r'\('
            assert len(re.findall(pattern,code))==len(re.findall(pattern,text)),(name,op)
        code=re.sub(r'let mut (mismatches|failures|visible|counterpart) = Vec::new\(\);','',code)
        code+='\npub(super) fn cases()->crate::Result<()> {\n'
        for case in names:
            assert "fn "+case+"(" in code
            suffix="" if case=="painted_scroll_fixture_compiles" else "?"
            code+=f'crate::emit(crate::json!(["case","{case}"])); {case}(){suffix};\n'
        for child in children:
            code+="painted_"+child+"::cases()?;\n"
        (folder/path.name).write_text(code+"Ok(()) }\n")
    end="\nOk(()) }\n"
    s=body("dismissal")
    save("dismissal",s(1,1)+s(15,17)+s(20,50)+"}}"+end)
    s=body("viewport_work")
    save("viewport_work",s(1,44)+s(48,89)+"}}}}}"+end)
    s=body("paint_capture")
    (folder/"paint_capture.rs").write_text(s(1,1)+s(8,12)+s(14,26)+"|_,_,_,_,_| Ok(None)) }\n")
    children=["back_transition","backing","focus","margins","sheet","updates"]
    s=body("painted_repairs")
    save("painted_repairs",s(1,28)+s(30,34)+'crate::emit(json!(["appearance_plan",crate::views::project(&plan).bindings,exact_apple_tool::selection::appearance(&plan)]));}\n'+s(39,54)+s(75,75)+s(77,77)+"}}"+end,children)
    s=body("painted_back_transition")
    save("painted_back_transition",s(1,4)+s(8,29)+s(57,58)+"}}}"+end)
    s=body("painted_backing")
    save("painted_backing",s(1,1)+s(20,20)+s(24,58)+s(87,88)+"}"+s(99,101)+"}}}}"+end)
    s=body("painted_focus")
    save("painted_focus",s(1,1)+s(5,21)+s(56,63)+"}}"+end)
    s=body("painted_margins")
    save("painted_margins","use super::*; use crate::{paint_capture,set_appearance as appearance};\n"+
         s(29,54)+s(60,60)+"}}}"+end)
    s=body("painted_sheet")
    save("painted_sheet","use super::*; use crate::set_appearance as appearance;\n"+s(9,26)+s(59,66)+"}}}"+end)
    s=body("painted_updates")
    save("painted_updates","use super::*; use crate::walk_with_capture;\n"+s(6,18)+"|_,_,_,_,_| Ok(None)) }\n"+
         s(53,77)+s(85,103)+"}"+end+s(120,154)+s(183,183)+"?; }}}"+end+
         s(196,219)+s(265,272)+s(284,285)+"}}}}"+end)


def harvest():
    env=setup()
    stage(tree/"apple/tool/examples/nav_phase")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        env["NAV_SCRATCH"]=tmp
        stock=(work/"navigation-stock.log").read_text()
        listing=re.findall(r"Running tests/navigation_phase.rs \((.+)\)",stock)
        assert len(listing)==1 and Path(listing[0]).is_relative_to(work)
        env["NAV_LIST"]=listing[0]
        env.pop("EXACT_PAINT_REPEATS",None)
        folder=Path(tmp)
        (folder/"apps/hello").mkdir(parents=True)
        shutil.copyfile(tree/"apps/hello/app.json",folder/"apps/hello/app.json")
        cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","nav_phase"]
        with (work/"phase-build.log").open("w") as log:
            result=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
        counts=Counter(json.loads(line)[0] for line in result.splitlines())
        print(counts,flush=True)
        assert counts["case"]==25
        sources=[sha256((folder/f"source-{i}.contract").read_bytes()).hexdigest() for i in range(counts["build"])]
        (work/"phase.jsonl").write_text(result)
        (work/"phase-sources.json").write_text(json.dumps(sources,indent=2)+"\n")


if __name__=="__main__":harvest()

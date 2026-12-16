"""Extract the nine device input loops and the original hostless oracle."""
import re
import stock
from fields import lines,tests


def module():
    s=lines(tests/"navigation_phase.rs")
    end="\nOk(()) }\n"
    body=s(28,47)+s(81,145)+s(1065,1102)
    body=body.replace("    rows\n}",'    emit(json!(["oracle",cold,steps,rows]));\n    rows\n}')
    body=body.replace("            let Answered::Node(Some(node)) = engine\n                .sync",'''            emit(json!(["control",name,id]));
            let Answered::Node(Some(node)) = engine
                .sync''')
    body=body.replace('let selected = if read("oracle-tab")', 'let tab=read("oracle-tab"); emit(json!(["read",cold,texts,tab])); let selected = if tab')
    body+=s(377,395)+s(397,421)+s(438,438)+s(499,501)+"}"+s(506,508)+"}"+s(518,524)+"}}}}"+end
    body=body.replace(", ready)?",")?")
    body+=s(579,589)+s(596,596)+s(600,608)+"}"+end
    body+=s(621,630)+s(633,652)+"}}}"+s(677,677)+end
    body+=s(685,704)+"}"+end
    body+=s(746,755)+s(757,775)+s(782,783)+"}}"+end
    body+=s(838,840)+s(842,869)+s(884,892)+"}}"+s(901,909)+"}"+s(914,918)+"}"+s(929,929)+s(932,933)+"}}"+end
    body+=s(986,1000)+s(1002,1012)+s(1016,1024)+"}}"+end
    body+=s(1040,1058)+"}"+end
    body+=s(1133,1135)+s(1140,1191)+"}}}"+end
    body+=s(1282,1294)+s(1296,1322)
    body+=s(1326,1335)+s(1338,1369)+"}"+s(1383,1387)+s(1404,1404)+s(1407,1408)+s(1413,1413)+"}"+s(1422,1426)+"}"+end
    body+=s(1440,1453)+s(1455,1461)+"}"+s(1466,1466)+"}"+end
    body=body.replace('include_str!("navigation/', 'include_str!("').replace('../../../scene/tables/scene.json','../../../../scene/tables/scene.json')
    body+=s(54,62).replace("#[test]","")
    body+=s(1482,1498)
    text=(tests/"navigation_phase.rs").read_text()
    names=re.findall(r'#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(',text)
    assert len(names)==13
    for op in ("build_app_from","walk","walk_capturing","oracle"):
        pattern=r'\b'+op+r'\('
        assert len(re.findall(pattern,body))==len(re.findall(pattern,text))-{"walk":1,"walk_capturing":2}.get(op,0),(op,len(re.findall(pattern,body)),len(re.findall(pattern,text)))
    body+='\nfn matrix()->Result<()> {\n'
    for name in names:
        assert "fn "+name+"(" in body
        suffix="?" if "fn "+name+"() -> Result<()>" in body else ""
        body+=f'emit(json!(["case","{name}"])); {name}(){suffix};\n'
    return body+"Ok(()) }\n"

from pathlib import Path as P


def harvest(root, work, run, vectors):
    src=(root/"web/src/motion.rs").read_text()
    required=src[src.index("    let mut required"):src.index("    for section in Parser")]
    program=P("oracle/exports.rs").read_text().replace("// Original required-export declaration.",required)
    (work/"exports.rs").write_text(program)
    run("rustc","-O","--edition=2021","exports.rs","-o","exports",cwd=work)
    vectors("exports",run(work/"exports"))


def tests(lines):
    lines.append(P("oracle/exports.lsrk").read_text())
    rows=P("oracle/exports.txt").read_text().splitlines()
    for i in range(0,len(rows),16):
        body=[f"pub fn test_web_css_exports_{i}() -> bool:", "\tfacets fuel"]
        for row in rows[i:i+16]:
            photo,mask,want=row.split(" ")
            if want=="-": want=""
            body.append(f'\tif not web_css_test_exports(photo: {str(photo=="1").lower()}, seen: {mask}, want: b"{want}"): return false')
        lines.append("\n".join(body+["\treturn true"]))

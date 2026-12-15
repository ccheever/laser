from pathlib import Path as P


def harvest(css,work,run,vectors):
    functions=css[css.index("pub(crate) fn can_share_class"):css.index("fn split_declarations")]
    (work/"site.rs").write_text(P("oracle/site.rs").read_text()+functions)
    run("rustc","-O","--edition=2021","site.rs","-o","site",cwd=work)
    vectors("site",run(work/"site"))


def tests(lines):
    lines.append(P("oracle/site.lsrk").read_text())
    rows=P("oracle/site.txt").read_text().splitlines()
    for i in range(0,len(rows),16):
        body=[f"pub fn test_web_css_binding_site_{i}() -> bool:", "\tfacets fuel"]
        for row in rows[i:i+16]:
            word,a,b,c,expect,dynamic,share=row.split()
            body.append(f"\tif not web_css_test_site(row: {word}, changing: {a}, window: {b}, tuples: {c}, expect: {expect}, dynamic: {dynamic}, share: {share}): return false")
        lines.append("\n".join(body+["\treturn true"]))

"""Add observers at call sites in scratch. Leave stock and integrated tests alone."""
import re


def fixture(d, entry):
    if entry=="color":
        # Include every inline input verbatim, including lists of bad forms.
        import json
        inputs=[]
        for name in ("color","color/css"):
            body=(d/"stock/motion/src"/(name+".rs")).read_text().split("#[cfg(test)]")[1]
            inputs.extend(re.findall(r'"([^"\n]*)"',body))
        assert len(inputs)>100
        (d/"paint_cases.rs").write_text("const INPUTS:&[&str]=&"+json.dumps(inputs,ensure_ascii=False)+";")
        return
    if entry=="transition":
        import json
        root=d/"stock/motion"
        inputs=[]
        for path in [root/"src/parse.rs", *sorted((root/"tests").rglob("*.rs"))]:
            inputs.extend(re.findall(r'Transitions::parse\(\s*"([^"\\]*)"',path.read_text()))
        assert len(inputs)>25
        (d/"transition_inputs.rs").write_text("&"+json.dumps(inputs,ensure_ascii=False))
        return
    if entry=="parse":
        body=(d/"stock/motion/src/parse.rs").read_text().split("#[cfg(test)]")[1]
        names=re.findall(r"#\[test\]\s+fn (\w+)\(",body)
        assert len(names)==6
        body=body.replace("#[test]","").replace("Transitions::parse(","crate::observe(")
        actions="".join(n+"();\n" for n in names)
        (d/"parse_cases.rs").write_text(body[:body.rindex("}")]+"pub fn run(){\n"+actions+"}\n}\n")
        return
    if entry=="path":
        source=(d/"stock/motion/src/path.rs").read_text()
        tests=source.split("#[cfg(test)]",1)[1]
        tests=tests.replace("#[test]", "").replace("fn matched_paths_move_number_by_number_and_arc_flags_flip_half_way()", "pub fn run_cases()")
        tests=tests.replace(".interpolable(", ".capture_match(").replace(".lerp(", ".capture_lerp(")
        assert "pub fn run_cases()" in tests
        (d/"path_cases.rs").write_text(tests)
        return
    if entry not in ("easing", "spring", "uikit"):
        return
    path = d / "stock/motion/tests/it" / (entry+".rs")
    test = path.read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(", test)
    assert len(names) == {"easing":9,"spring":11,"uikit":14}[entry]
    if entry=="uikit":
        test=test.replace("uikit::{self, Branch", "uikit::{Branch")
        test=test.replace("../fixtures/", "stock/motion/tests/fixtures/")
    if entry=="spring":
        test = test.replace(".sample(", ".capture_sample(")
        test = test.replace(".settle_time(", ".capture_settle_time(")
        test = test.replace("keyframes(&", "capture_frames(&")
    test = test.replace("#[test]", "").replace(".progress(", ".capture_progress(")
    test = test.replace(".validate()", ".capture_validate()")
    # Avoid inner module comments in the include! expansion.
    test = test.replace("//!", "//")
    (d/"cases.rs").write_text(test+"\nfn run_cases() {\n"+"".join(n+"();\n" for n in names)+"}\n")


def declarations(original, names, constants=()):
    """Copy documented public records, enums and constants with no Rust impls."""
    parts=[]
    for name in names:
        decl=re.search(r"^pub (?:struct|enum) "+name+r" \{.*?^\}",original,re.M|re.S)
        start=original.rindex("\n\n",0,decl.start())
        parts.append(original[start:decl.end()])
    for name in constants:
        decl=re.search(r"^pub const "+name+r": .*?;",original,re.M)
        start=original.rindex("\n\n",0,decl.start())
        parts.append(original[start:decl.end()])
    result="\n".join(parts)
    assert "fn " not in result
    return result

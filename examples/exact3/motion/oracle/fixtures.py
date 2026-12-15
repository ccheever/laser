"""Add observers at call sites in scratch. Leave stock and integrated tests alone."""
import re


def fixture(d, entry):
    if entry != "easing":
        return
    path = d / "stock/motion/tests/it" / (entry+".rs")
    test = path.read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(", test)
    assert len(names) == 9
    test = test.replace("#[test]", "").replace(".progress(", ".capture_progress(")
    test = test.replace(".validate()", ".capture_validate()")
    # Avoid inner module comments in the include! expansion.
    test = test.replace("//!", "//")
    (d/"cases.rs").write_text(test+"\nfn run_cases() {\n"+"".join(n+"();\n" for n in names)+"}\n")

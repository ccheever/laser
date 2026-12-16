"""Install once after the participating adapters have been composed."""
import re
import shutil
from pathlib import Path


def install(pkg, groups):
    src = pkg / "src"
    shutil.copyfile(Path(__file__).with_suffix(".rs"), src / "ah_diagnostic.rs")
    path = src / "lib.rs"
    s = path.read_text().replace("pub(crate) error: String,", "pub(crate) error: ah_diagnostic::Diagnostic,")
    s = s.replace("error: String::new(),", "error: ah_diagnostic::Diagnostic::default(),")
    assert s.count("ah_diagnostic::Diagnostic") == 2
    path.write_text(s + "\nmod ah_diagnostic;\n")

    # Single-group runs still compile stock code in the other two files.
    path = src / "deadlines.rs"
    s = path.read_text()
    for tag, name in enumerate(("pre-wake turn", "deadline post", "deadline wake"), 1):
        s = s.replace('self.error = format!("'+name+' refused: {other:?}");',
                      f'self.error.set({tag}, other as u32, "", "");')
    assert "self.error =" not in s
    path.write_text(s)
    path = src / "window.rs"
    s = re.sub(r'self.error\s*=\s*format!\("open .*?e\.fix\);',
               'self.error.set(5, e.reason as u32 + 1, &url_named(url), e.fix);', path.read_text())
    s = s.replace('self.error = e;', 'self.error.set(0, 0, &e, "");')
    s = s.replace('self.error=result.err().unwrap();', 'self.error.set(0, 0, &result.err().unwrap(), "");')
    assert s.count("self.error.set(") == 2
    path.write_text(s)
    path = src / "flight.rs"
    s = path.read_text().replace("self.error = err;", 'self.error.set(0, 0, &err, "");')
    s = re.sub(r'self.error\s*=\s*"scene emitted colour roles without --cfg exact_dynamic_colours"\s*\.into\(\);',
               'self.error.set(4, 0, "", "");', s)
    assert s.count("self.error.set(") == 3
    path.write_text(s)
    if "effects" in groups:
        target = ("deadlines", "committed_due_action_still_reports_ran")
    elif "window" in groups or "flight" in groups:
        target = ("exact_android", "a_refused_url_is_named")
    else:
        return {}
    return {"ah_message_write": ("0", *target), "ah_message_view": ("0", *target)}

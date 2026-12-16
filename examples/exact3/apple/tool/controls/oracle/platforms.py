"""Supplement the unchanged platform tests with actual K-generated Swift calls."""
from pathlib import Path
import platform
import re
import shutil

import check
from adapter import overlay

work = check.work
swift = overlay.tree / "apple/swift"
tests = overlay.tool / "tests"


def run(args, **kwargs):
    return check.run(args, cwd=work, env=overlay.isolated(), **kwargs)


def fragment(kind):
    return run([work / "fragment", kind])


def date_picker():
    harness = (tests / "DatePickerHarness.swift").read_text()
    fixture = (tests / "date_picker.rs").read_text()
    zones = re.findall(r'"([A-Za-z_]+/[A-Za-z_]+)"', fixture.split("for zone in [")[1].split("]")[0])
    calls = harness.count("view.syncDatePicker(7)")
    if not calls or len(zones) != 3:
        raise ValueError("date fixture changed")
    # Keep every assertion and every mock event. Route each synchronization
    # through the emitted hook and check its sibling type and predicate.
    harness = harness.replace("view.syncDatePicker(7)",
                              "MainActor.assumeIsolated { datePickerFace(view, 7) }")
    harness += """
MainActor.assumeIsolated {
  precondition(datePickerType(view) == SceneDatePicker.self)
  precondition(isDatePicker(view, picker))
  precondition(!isDatePicker(view, UIDatePicker()))
}
"""
    source = (swift / "DatePicker.swift").read_text().replace("import UIKit", harness)
    source += "\ntypealias UIView = UIDatePicker\n" + fragment("date")
    (work / "main.swift").write_text(source)
    cmd = ["xcrun", "swiftc", "main.swift", "-o", "picker"]
    run(cmd, log="picker.log")
    for zone in zones:
        check.run([work / "picker"], env=dict(overlay.isolated(), TZ=zone), cwd=work)
    return dict(command=" ".join(cmd), zones=zones, sync_sites=calls)


def textarea():
    fixture = (tests / "s2_textarea.rs").read_text()
    harness = fixture.split('TEXTAREA_HARNESS_SWIFT: &str = r#"')[1].split('"#;')[0]
    flags = re.findall(r'"(\w+)"', fixture.split("let defines = [")[1].split("]")[0])
    def files(*names):
        return "\n".join((swift / (name + ".swift")).read_text() for name in names)
    (work / "Field.swift").write_text(files("Field", "FieldEvents"))
    (work / "TextArea.swift").write_text(files("TextArea", "InsetTextField", "GrowingTextArea"))
    target = ("arm64" if platform.machine() == "arm64" else "x86_64") + "-apple-ios16.0-simulator"
    sdk = run(["xcrun", "--sdk", "iphonesimulator", "--show-sdk-path"]).strip()
    results = []
    for kind, cls in (("fixed", "SceneTextArea"), ("growing", "GrowingTextArea")):
        anchor = "host.installTextArea("
        if harness.count(anchor) != 2 or f"= {cls}(frame:" not in harness:
            raise ValueError("textarea fixture changed")
        linked = harness.replace(anchor, f"precondition(textAreaViewType(host) == {cls}.self)\n    " + anchor, 1)
        (work / "Harness.swift").write_text(linked + "\n" + fragment(kind))
        for options in (flags, flags[:-1]):
            name = kind + str(len(options))
            cmd = ["xcrun", "swiftc", "-parse-as-library", "-target", target, "-swift-version", "5"]
            for flag in options:
                cmd.extend(["-D", flag])
            cmd.extend(["Field.swift", "TextArea.swift", "Harness.swift", "-o", name])
            run(cmd + ["-sdk", sdk], log=name + ".log")
            results.append(" ".join(cmd) + " -sdk $SIM_SDK")
    return dict(compiled=results, executed=False)


def probe():
    if platform.system() != "Darwin":
        return dict(skipped="Apple SDK unavailable")
    shutil.copyfile(overlay.base / "bridge.rs", work / "bridge.rs")
    shutil.copyfile("controls/oracle/platform.rs", work / "platform.rs")
    cmd = ["rustc", "--edition=2021", "platform.rs", "-L", "native=.", "-l", "static=at", "-o", "fragment"]
    run(cmd)
    return dict(command=" ".join(cmd), date_picker=date_picker(), textarea=textarea())

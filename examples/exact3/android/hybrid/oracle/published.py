"""Stage published Android engine, plan and launch providers."""
from pathlib import Path
import re
import shutil


def compose(root, work):
    src = root / "shared/published"
    owner = src / "vendor/engine/core-engine"
    plan = src / "vendor/plan"
    engine = ("types.lsrk", "shell.lsrk", "publication.lsrk", "services.lsrk")
    files = [owner / name for name in engine]
    # The Android types module already has the basename types.lsrk.
    # Join the engine production siblings in their own module.
    (work / "ce_android.lsrk").write_text("\n".join(
        line for path in files for line in path.read_text().splitlines()
        if not line.startswith("from ")) + "\n")
    for name in ("records", "tables", "rows", "plan"):
        path = plan / "shared" / (name + ".lsrk")
        files.append(path)
        shutil.copyfile(path, work / path.name)
    # The launch group's production closure includes private helpers.
    # Import the 21 identical shared records from their published home.
    pattern = r"^(?:pub )?record (\w+):\n((?:\t[^\n]+\n)+)"
    records = dict(re.findall(pattern, (work / "records.lsrk").read_text(), re.M))
    names = []

    def replace(match):
        name, fields = match.groups()
        if name not in records:
            return match.group()
        assert records[name] == fields, name
        names.append(name)
        return ""

    files.extend([plan / "launch_set.lsrk", src / "launch.lsrk"])
    launch = re.sub(pattern, replace, files[-2].read_text(), flags=re.M)
    # The containing Android graph already contributes public base
    # symbols from base/text. Keep the closure's internal helpers local.
    for name in ("base_validate", "base_scalar"):
        launch = launch.replace(f"pub fn {name}(", f"fn {name}(")
    wire = re.search(r"pub fn plan_schema_wire_row.*?\n\n", launch, re.S).group()
    assert wire in (work / "rows.lsrk").read_text()
    launch = 'from "rows.lsrk" import plan_schema_wire_row\n' + launch.replace(wire, "")
    assert len(set(names)) == len(names) == 21
    (work / "android_launch.lsrk").write_text(
        'from "records.lsrk" import ' + ", ".join(names) + "\n" +
        launch + "\n" + files[-1].read_text())
    target = work / "hybrid.lsrk"
    original = target.read_text() if target.exists() else ""
    imports, body = [], []
    for path in (src / "engine.lsrk", src / "plan.lsrk"):
        files.append(path)
        for line in path.read_text().splitlines():
            (imports if line.startswith("from ") else body).append(line)
    target.write_text("\n".join(imports + [original] + body) + "\n")
    return [str(path.relative_to(root)) for path in files]


if __name__ == "__main__":
    import sys
    print(compose(Path.cwd(), Path(sys.argv[1])))

"""Check the native adapter against a real K library and an alternate K answer."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

src = Path(__file__).resolve().parent
real, probe = (Path(arg).resolve() for arg in sys.argv[1:])
with tempfile.TemporaryDirectory(prefix="comparison-") as tmp:
    out = Path(tmp)
    shutil.copyfile(src / "check.rs", out / "check.rs")
    original = (src / "adapter.rs").read_text()
    call = "let status = unsafe { laser_lookup(key, &mut value) };"
    fallback = "value = crate::reference(key).map_or(0, |v| u64::from(v) + 1);"
    if original.count(call) != 1:
        raise RuntimeError("update the fault locations in adapter.rs")

    for fault, code in [
        ("clean", original),
        ("skip", original.replace(call, fallback + " let status = 0;")),
        ("replace", original.replace(call, call + " " + fallback)),
    ]:
        (out / "adapter.rs").write_text(code)
        for mode, lib in [("real", real), ("probe", probe)]:
            subprocess.run(["rustc", "--edition=2024", "check.rs", "-C", "link-arg=" + str(lib),
                            "-o", "compare"], cwd=out, check=True)
            result = subprocess.run([out / "compare", mode], capture_output=True, text=True)
            if mode == "probe" and fault != "clean":
                if result.returncode == 0 or "wrong answer for 0" not in result.stderr:
                    raise RuntimeError(f"{fault} escaped the comparison or failed elsewhere")
                print("Rejected", fault, flush=True)
            elif result.returncode:
                raise RuntimeError(result.stderr)

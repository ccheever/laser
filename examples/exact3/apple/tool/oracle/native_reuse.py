"""Optional native report reuse between local targets runs only."""
import hashlib
import json
from pathlib import Path
import platform

import native_report


def open_targets(previous):
    if previous is None:
        return None
    if not previous:
        return {}
    folder = Path(previous)
    report = json.loads((folder / "joined-targets.json").read_bytes())
    if report["failures"] or report["joined_wasm"]["calls"] != 5:
        raise ValueError("previous targets did not pass")
    return {"folder": folder, "suites": report["shared_interfaces"]}


def key(root, env, pin, hashes, entry):
    # Module membership and all its input bytes are in hashes. Adding
    # an unrelated row to the module registry cannot change this suite.
    sources = ["shared_checks.py", "native_reuse.py", "native_report.py",
               "compiler_guard.py", "environment.sh", "combined.py"]
    drivers = {n: hashlib.sha256((root / "oracle" / n).read_bytes()).hexdigest()
               for n in sources}
    settings = {k: env.get(k) for k in ("SDKROOT", "PATH", "CC", "CFLAGS",
                "DEVELOPER_DIR", "MACOSX_DEPLOYMENT_TARGET", "EXACT3_PIN",
                "ASAN_OPTIONS", "UBSAN_OPTIONS")}
    value = [entry, pin, drivers, hashes, settings, platform.uname()._asdict()]
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def restore(prior, work, suite, entry, count, expected, hashes):
    old = prior.get("suites", {}).get(suite, {})
    if old.get("native_key") != expected or old.get("files") != hashes:
        return False
    source = prior["folder"] / "shared" / suite / "native.log"
    data = source.read_bytes()
    if hashlib.sha256(data).hexdigest() != old["native_sha256"]:
        raise ValueError(f"{suite}: earlier native report changed")
    if old["native"] != count or old["wasm"] != count:
        raise ValueError(f"{suite}: earlier target counts disagree")
    native_report.validate(json.loads(data), 0, entry, count)
    (work / "native.log").write_bytes(data)
    return True

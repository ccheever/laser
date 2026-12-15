"""Run the normally ignored tests that need only the Android SDK and a JDK.

Both the reference and the staged (mixed adapter) binaries recorded by the
full check run the same selection. In the staged binaries every K entry
records its first call (AT_TRACE); each K entry that the staged adapter names
and these tests reach must also fail them when it alone is skipped (AT_SKIP).
"""
import csv, json, os, re, subprocess, sys
from pathlib import Path

env = os.environ.copy()
target = Path(env["CARGO_TARGET_DIR"]).resolve()
work = target / "android-tool"
sdk = Path(env["ANDROID_HOME"])
java = Path(env["JAVA_HOME"]) / "bin"
aapt = sdk / "build-tools/37.0.0/aapt2"
jar = sdk / "platforms/android-36/android.jar"
for dependency in (java/"javac", java/"javap", aapt, jar):
    if not dependency.is_file():
        sys.exit("missing " + str(dependency))
home = work / "sdk-home"
home.mkdir(parents=True, exist_ok=True)
# The tool finds rustup's cargo through RUSTUP_HOME or HOME/.rustup, and
# cargo finds its offline registry through CARGO_HOME or HOME/.cargo. Keep
# both on the real installation while HOME points at the scratch directory.
for var, default in (("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")):
    if var not in env and (Path.home()/default).is_dir():
        env[var] = str(Path.home()/default)
env.update(HOME=str(home), TMPDIR=str(home), ANDROID_USER_HOME=str(home),
           JAVA_TOOL_OPTIONS=f"-Duser.home={home} -Djava.io.tmpdir={home}",
           PATH=str(java)+os.pathsep+env["PATH"], EXACT_AAPT2=str(aapt),
           EXACT_ANDROID_JAR=str(jar), EXACT_ANDROID_PACKAGE="dev.exact.orders")
env.pop("AT_SKIP", None)
env.pop("AT_TRACE", None)
# (test binary as cargo reports it, filter, exact)
selections = [("unittests src/lib.rs", "seeded_aapt2_", False),
              ("tests/apk.rs", "hourly_links_module_manifest_fragments_into_the_apk", True)]
report = dict(command="test binaries --ignored FILTER --test-threads=1", platform=36,
              build_tools="37.0.0", compiler=env["K_PIN"], exact3=env["EXACT3_PIN"])

def binaries(name):
    log = (work/(name+".log")).read_text()
    root = Path(env["RUST_TREE"]) if name=="reference" else work/"overlay"
    found = []
    for label, filt, exact in selections:
        binary = Path(re.search(r"Running "+re.escape(label)+r" \((.+)\)", log).group(1))
        if not binary.is_absolute():
            binary = root/binary
        if target not in binary.resolve().parents:
            sys.exit("unexpected test executable")
        args = ["--ignored", filt, "--test-threads=1"] + (["--exact"] if exact else [])
        found.append((binary, args))
    return found

def run_all(name, extra):
    out, passed, selected, code = "", [], [], 0
    for binary, args in binaries(name):
        inventory = subprocess.run([binary, "--list", *args[:2]] + args[3:], cwd=home, env=env,
                                   check=True, capture_output=True, text=True)
        selected += re.findall(r"^(\S+): test$", inventory.stdout, re.M)
        result = subprocess.run([binary, *args], cwd=home, env=dict(env, **extra),
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        out += result.stdout
        code = code or result.returncode
        passed += re.findall(r"^test (\S+) \.\.\. ok$", result.stdout, re.M)
    return code, sorted(selected), sorted(passed), out

for name in ("reference", "adapter"):
    trace = work / (name + "-sdk.trace")
    trace.unlink(missing_ok=True)
    code, selected, passed, out = run_all(name, dict(AT_TRACE=str(trace)))
    print(name, out, flush=True)
    (work/(name+"-sdk.log")).write_text(out)
    if not selected:
        sys.exit("no SDK tests selected")
    report[name] = dict(exit=code, selected=selected, passed=passed)
    if name == "adapter":
        called = sorted(set(trace.read_text().split())) if trace.exists() else []
        report[name]["k_entries_called"] = called
ok = (report["reference"]["selected"] == report["adapter"]["selected"] and
      not any(report[k]["exit"] or report[k]["passed"] != report[k]["selected"] for k in ("reference", "adapter")))
# The entries the default suite cannot reach: each one these tests reach
# must be load-bearing.
with open("oracle/rung3-unreached.tsv") as rows:
    unreached = [row["binding"] for row in csv.DictReader(rows, delimiter="\t")]
reached = [b for b in unreached if b in report["adapter"]["k_entries_called"]]
refused = []
for binding in reached:
    skipped = work / "sdk-skipped.txt"
    skipped.unlink(missing_ok=True)
    code, _, passed, out = run_all("adapter", dict(AT_SKIP=binding, AT_SKIPPED=str(skipped)))
    marked = skipped.exists() and binding in skipped.read_text().split()
    if marked and passed != report["adapter"]["selected"]:
        refused.append(binding)
    else:
        print("SDK test does not depend on", binding, flush=True)
        ok = False
report["adapter"]["unreached_by_default_reached_here"] = reached
report["adapter"]["refused_when_skipped"] = refused
Path("oracle/sdk.json").write_text(json.dumps(report, indent=2)+"\n")
if not ok:
    sys.exit(1)

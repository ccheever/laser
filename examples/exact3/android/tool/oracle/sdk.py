"""Run the two opt-in aapt2 tests from the Cargo binaries reported by check.sh."""
import json, os, re, subprocess, sys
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
env.update(HOME=str(home), TMPDIR=str(home), ANDROID_USER_HOME=str(home),
           JAVA_TOOL_OPTIONS=f"-Duser.home={home} -Djava.io.tmpdir={home}",
           PATH=str(java)+os.pathsep+env["PATH"], EXACT_AAPT2=str(aapt),
           EXACT_ANDROID_JAR=str(jar), EXACT_ANDROID_PACKAGE="dev.exact.orders")
args = ["--ignored", "seeded_aapt2_", "--test-threads=1"]
report = dict(command="lib test binary " + " ".join(args), platform=36,
              build_tools="37.0.0", compiler=env["K_PIN"], exact3=env["EXACT3_PIN"])
for name in ("reference", "adapter"):
    log = (work/(name+".log")).read_text()
    binary = Path(re.search(r"Running unittests src/lib.rs \((.+)\)", log).group(1))
    if not binary.is_absolute():
        root = Path(env["RUST_TREE"]) if name=="reference" else work/"overlay"
        binary = root/binary
    if target not in binary.resolve().parents or not binary.name.startswith("exact_android_tool-"):
        sys.exit("unexpected test executable")
    inventory = subprocess.run([binary,"--list","--ignored","seeded_aapt2_"],
            cwd=home,env=env,check=True,capture_output=True,text=True)
    selected = sorted(re.findall(r"^(\S+): test$",inventory.stdout,re.M))
    if not selected:
        sys.exit("no aapt2 probes selected")
    result = subprocess.run([binary, *args], cwd=home, env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(name, result.stdout, flush=True)
    (work/(name+"-sdk.log")).write_text(result.stdout)
    passed = re.findall(r"^test (\S+) \.\.\. ok$", result.stdout, re.M)
    report[name]=dict(exit=result.returncode, selected=selected, passed=sorted(passed))
Path("oracle/sdk.json").write_text(json.dumps(report,indent=2)+"\n")
if (report["reference"]["selected"] != report["adapter"]["selected"] or
    any(report[k]["exit"] or report[k]["passed"] != report[k]["selected"] for k in ("reference","adapter"))):
    sys.exit(1)

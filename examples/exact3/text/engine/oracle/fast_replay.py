"""Run fixed answers on the native development backend before a full replay."""
from pathlib import Path
import os
import platform
import re
import subprocess
import sys


def compile_observer(base, recording, harness):
    # Rust and its generated declarations are fixed inputs. Compile just once,
    # outside kmutate's per-fault copies. The changed K library links last.
    wrapper = base/"observer.rs"
    wrapper.write_text(harness.read_text()+'''
#[no_mangle]
pub extern "C" fn te_compare() { main() }
''')
    subprocess.run(["rustc", "--edition=2021", "--crate-type=staticlib", "-C", "panic=abort",
                    wrapper, "-o", base/"observer.a"], check=True,
                   env=dict(os.environ, TMPDIR=str(recording)))


def run(unit, owner=None):
    base = Path(os.environ["TE_BASE"])
    command = [os.environ["LASER"], "build", unit.name, "--dev", "--target=native64",
               "--lean", "--emit-abi", "quick", "--static-lib", "libquick.a"]
    link = ["clang", "-O0", "compare_fast.c"]
    if owner:
        command.remove("--target=native64")  # Owner builds select the native backend.
        command += ["--owner", owner]
        if unit.stem == "parts":
            command += ["--paged"]
        main = 'void te_compare(void);\nint main(void) { te_compare(); return 0; }'
        link.append(base/"observer.a")
    else:
        # Test declarations local to a native-only unit may lack ABI markers.
        # Export them only in this throwaway copy, leaving their bodies intact.
        source = unit.read_text()
        pattern = r"(?m)^(@export_abi\n)?((?:pub )?fn (test_\w+)\(\) -> bool:)"
        tests = [m[3] for m in re.finditer(pattern, source)]
        if not tests:
            raise RuntimeError(f"no fixed tests in {unit}")
        source = re.sub(pattern, r"@export_abi\n\2", source)
        unit.write_text(source)
        main = (f'#include "quick/{unit.stem}.h"\nint main(void) {{\n'
                + ''.join(f'  {{ bool answer = false; if (laser_{name}(&answer) || !answer) return 1; }}\n'
                          for name in tests)
                + '  return 0;\n}\n')
    Path("compare_fast.c").write_text(main)
    subprocess.run(command, check=True)
    link += ["libquick.a", "-lm"]
    if owner:
        link += (["-framework", "Security", "-framework", "CoreFoundation", "-liconv"]
                 if platform.system() == "Darwin" else ["-lpthread", "-ldl"])
    subprocess.run(link+["-o","compare_fast"], check=True)
    binary = Path("compare_fast").resolve()
    return subprocess.call([binary], cwd=base/"records" if owner else Path.cwd())


def candidate():
    from mutate import targets
    key = os.environ["TE_KEY"]
    if key.startswith("shared/"):
        # Keep the original shared test for the full command.
        src = Path(key.split("/")[1]+"_test.lsrk")
        unit = Path("fast_import.lsrk")
        unit.write_bytes(src.read_bytes())
        return run(unit)
    base = Path(os.environ["TE_BASE"])
    entry = targets[key]
    original = Path(Path(key).name+".lsrk").read_text()
    joined = (base/"before").read_text()+re.sub('^from .*$', '', original, flags=re.M).strip()+(base/"after").read_text()
    for fn in (base/"exports").read_text().splitlines():
        joined = re.sub("^fn "+fn+r"\(", "@export_abi\npub fn "+fn+"(", joined, flags=re.M)
    unit = Path("fixed.lsrk" if isinstance(entry, str) else entry[0]+".lsrk")
    unit.write_text(joined)
    return run(unit, None if isinstance(entry, str) else entry[1])


if __name__ == "__main__":
    sys.exit(candidate())

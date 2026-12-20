"""Differential checks for the frozen providers, outside the timed VM."""
import shutil
from placement import REGISTER
from compare import WORK, HERE, O4, O5, ROOT, SRC, bridge, command, objects, save

# Pinned O5 check.rs covers every byte at every position, malformed
# sequences, stop pairs, all two-byte inputs and long high-byte runs.
s = (SRC/"json_helpers.rs").read_text()
a = s.index("pub(crate) fn scan_json_string_ascii(")
b = s.index("\n}\n",s.index("unsafe fn scan_json_string_ascii_neon("))
(WORK/"shipping.rs").write_text(s[a:b+2]+"\n")
shutil.copyfile(SRC/"simd.rs",WORK/"simd.rs")
shutil.copyfile(O5/"vm/adapter.rs",WORK/"adapter.rs")
source = (O5/"vm/check.rs").read_text()
assert source.count("cases += 1;")==1
for call in ("shipping::scan_json_string_ascii","adapter::retry","adapter::delegate"):
    assert source.count("assert_eq!("+call+"(bytes), want);")==1
results = {}
for arm in ("k","matched","mixed","expert","tuned","inline","register"):
    if arm=="inline":
        text = (HERE/"inline.rs").read_text()
        objs = []
    elif arm=="register":
        text = REGISTER
        reg = WORK/"probe-register.o"
        command("rustc","--edition=2024","--crate-type=lib","--emit=obj","-O",
                "-Ctarget-cpu=native",HERE/"register.rs","-o",reg)
        objs = [reg]
    else:
        text = bridge(arm)[0]
        objs = [objects(arm,0)[-1]]
    text = text.replace("crate::json::","crate::shipping::")
    (WORK/"external.rs").write_text(text)
    probe = "mod external;\n"+source.replace("cases += 1;",
                "assert_eq!(external::scan(bytes), want); cases += 1;")
    (WORK/"check.rs").write_text(probe)
    name = "check-"+arm
    inputs = [WORK/"delegate-0.o",*objs]
    command("rustc","--edition=2024","-O","-Ctarget-cpu=native","-Cpanic=abort",
            *[f"-Clink-arg={obj}" for obj in inputs],"check.rs","-o",name)
    results[arm] = int(command(WORK/name))
    print(arm,results[arm])
assert len(set(results.values()))==1 and min(results.values())>0
# Each probe also checks these three. Report unique cases per entry.
results.update({name:results["k"] for name in ("shipping","retry","delegate")})
save(ROOT/"results/cases.json",results)

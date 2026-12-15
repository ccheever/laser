from pathlib import Path
import re

cases=Path("cases.lsrk").read_text()
tests=re.findall(r"^pub fn (test_cs_mem_\w+)\(\) -> bool:",cases,re.M)
assert tests
exports=[]
for index in range(0,len(tests),24):
    name=f"cs_mem_run_{index}"
    exports.extend(["--wasm-export","laser_"+name])
    cases+=f"\n@export_abi\npub fn {name}() -> u32:\n"
    batch=tests[index:index+24]
    for i,test in enumerate(batch):
        cases+=f"  if not {test}(): return {i+1}\n"
    cases+="  return 0\n"
Path("wasm_cases.lsrk").write_text(cases)
Path("wasm_tests.txt").write_text("\n".join(tests))
print(" ".join(exports))

"""Invalid codes must fail at the decoder precondition, on all three arms."""
from pathlib import Path
import json, os, subprocess

def check(source, changed=False):
    for code in (0,35):
        path=Path(f"reject{code}.lsrk")
        path.write_text(source+f"""
fn test_core_bad_fault_code() -> bool:
	facets no_gc
	let f=core_fault({code})
	return core_fault_code(f)>0
""")
        run=subprocess.run([os.environ["LASER"],"test",str(path),"--target=native64"],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if changed:
            assert run.returncode==0 and "1/1 passed" in run.stdout, run.stdout
            continue
        required=['pilot=Err("Trap(ContractViolation', 'precondition failed on `core_fault`',
                  'arm1=`test_core_bad_fault_code 4 0`', 'arm2=`test_core_bad_fault_code 4 0`',
                  '3-arm parity', '0/1 passed']
        assert run.returncode==1 and all(k in run.stdout for k in required), (code,run.stdout)

if __name__=="__main__":
    original=(Path(__file__).resolve().parents[1]/"types.lsrk").read_text()
    before="requires code>=1 and code<=CORE_LAST_FAULT"
    after="requires code>=1 or code<=CORE_LAST_FAULT"
    assert original.count(before)==1
    check(original)
    check(original.replace(before,after),True)
    print(json.dumps({"precondition":"core_fault","rejected_inputs":[0,35],
                      "arms":["native-o3","native-asan-ubsan","pilot"],
                      "before":before,"after":after,"mutations_rejected":1}))

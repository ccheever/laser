from pathlib import Path
import sys
def source():
    v=Path("vendor/motion")
    files=[v/"vendor"/"num"/f for f in "records decimal writer lib digits text utf8".split()]
    files += [v/"vendor"/"color"/f for f in "common math trig".split()]
    files += [v/f for f in "types wasm_runtime velocity word easing math spring".split()]
    files += [Path(f) for f in "codec session spring transitions engine holds gesture recognizers lib abi".split()]
    return "\n".join(f.with_suffix(".lsrk").read_text() for f in files)+"\n"
if __name__=="__main__":
    print(source())

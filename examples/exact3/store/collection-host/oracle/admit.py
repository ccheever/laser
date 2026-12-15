import json
from pathlib import Path
from publication import admission_code
from queue import literal


def check_admission(d,run,laser,verify,replay):
    code=admission_code()
    src=d/"admission.lsrk"
    src.write_text(code)
    proof=verify(src)
    run(laser,"build",src,"--lean","--release","--emit-abi",d/"admit","--static-lib",d/"libadmit.a")
    wrong=("spec[n-1]=binding","spec[n-1]=999")
    count=replay("gate",code+Path("oracle/admission.lsrk").read_text(),[wrong])
    reason=json.loads(Path("oracle/packets.jsonl").read_text().splitlines()[8])
    message=("collection descriptor: "+reason).encode()
    fault=code.replace(*wrong)+f"""pub fn test_ch_diagnostic() -> bool:
	var dst: FixedArray[u8, 320]=fixed_new()
	let got=ch_admit(target: b"native", edit dst: dst.as_mut_slice())
	if as_u32(got)!=110 or (got>>32)!={len(message)}: return false
	return dst.as_slice().eq_at(0, {literal(message)})
"""
    count+=replay("bad_binding",fault,[("collection descriptor: ","descriptor: ")])
    return proof,count

"""Replay the Rust worker's replies with the engine body as the only provider input."""
import json
from pathlib import Path
from queue import literal


def payload_tests(projected):
    code=Path("oracle/payload.lsrk").read_text()
    rows=[row for row in map(json.loads,Path("oracle/opened.jsonl").read_text().splitlines()) if row[0]==projected]
    assert len(rows)==16
    for start in (0,8):
        code+=f"""
pub fn test_ch_opened_{start}() -> bool:
	var state: FixedArray[u64,24]=fixed_new()
	var port: FixedArray[u64,2]=fixed_new()
	var bank: FixedArray[u8,160]=fixed_new()
"""
        for _,frame,outcome,body,debt,step,ticket,status,data,lease,prep,receipt in rows[start:start+8]:
            assert debt==0
            code+=f"\tif not ch_opened_case(edit state: state.as_mut_slice(), edit bank: bank.as_mut_slice(), edit port: port.as_mut_slice(), frame: {literal(frame)}, outcome: {outcome}, body: {literal(body)}, step: {step}, ticket: {ticket}, result: {status}, expected: {literal(data)}, lease: {lease}, prep: {prep}, receipt: {receipt}): return false\n"
        code+="\treturn true\n"
    return code

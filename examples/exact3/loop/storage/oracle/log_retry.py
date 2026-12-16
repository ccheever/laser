"""Account for the single import added in logprobe before editing a line."""
from pathlib import Path
import json,sys,logprobe,retry

def source(key,folder):
    code=logprobe.source(key,folder)
    if key=='segments':
        code+='''
@export_abi
pub fn lo_storage_bad_loan() -> u32:
	var p: FixedArray[u64,4]=fixed_new()
	var n: FixedArray[u8,63]=fixed_new()
	return lo_storage_segments(length: 0, first: b"", last: b"", edit plan: p.as_mut_slice(), edit notice: n.as_mut_slice())
'''
    return code

def verify(key,missed):
    old=retry.piece.source
    retry.piece.source=source
    try:
        return retry.verify(key,[dict(row,line=str(int(row['line'])+1)) for row in missed])
    finally:
        retry.piece.source=old

if __name__=='__main__':
    key=sys.argv[1]
    data=json.loads(Path('oracle',key+'-faults.json').read_text())
    verify(key,[row for row in data['rows'] if row['result']=='SURVIVED'])

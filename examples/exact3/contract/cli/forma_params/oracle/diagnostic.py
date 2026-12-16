from extra import Packet

def tests(oracle,literal):
    p=Packet(3)
    b=p.finish(p.strings(['file']),p.ids([]),p.ids([p.row(7,8,0,p.string('owner'))]))
    empty=Packet(3)
    other=empty.finish(empty.strings(['']),empty.ids([]),empty.ids([empty.row(7,8,0,empty.string('owner'))]))
    body=f'''
@export_abi
pub fn test_cli_fp_diagnostic() -> bool:
	let b={literal(b)}
	var slots: FixedArray[u32,20]=fixed_new()
	var lengths: FixedArray[u32,2]=fixed_new()
	var pos: FixedArray[u32,4]=fixed_new()
	var shown: FixedArray[u8,80]=fixed_new()
	var clean: FixedArray[u8,80]=fixed_new()
	var file: FixedArray[u8,80]=fixed_new()
	var dst: FixedArray[u8,80]=fixed_new()
	if cli_fp_message(message: b"",data: b"x",edit slots: slots.as_mut_slice(),edit lengths: lengths.as_mut_slice(),edit dst: dst.as_mut_slice())!=-2: return false
'''
    body+=f'''
	let z={literal(other)}
	pos[3]=CLI_FP_NONE
	if cli_fp_diagnose(b: z,message: b"",data: b"",design: b"fallback",id: b"id",line: 536870912,col: 9,format: true,edit slots: slots.as_mut_slice(),edit lengths: lengths.as_mut_slice(),edit pos: pos.as_mut_slice(),edit shown: shown.as_mut_slice(),edit clean: clean.as_mut_slice(),edit file: file.as_mut_slice(),edit dst: dst.as_mut_slice())!=10: return false
	if pos[3]!=0 or not dst.as_slice().eq_at(0,b":7:8: id: "): return false
'''
    for cap in range(6):
        widths=[4,3,3,4,17]
        if cap<5:widths[cap]-=1
        for line,fmt in [(536870912,True),(536870912,False),(2,True)]:
            expected=b'file:7:8: id: msg' if line!=2 else b'd:2:9: id: msg'
            n=(len(expected) if fmt else 3)
            if cap<3 or (cap==3 and line!=2) or (cap==4 and fmt and line!=2):n=-1
            buffers=','.join(f'edit {v}: {v}.as_mut_slice().take_mut({c})' for v,c in zip(('pos','shown','clean','file','dst'),widths))
            body+=f'\tif cli_fp_diagnose(b:,message: b"msg",data: b"",design: b"d",id: b"id",line: {line},col: 9,format: {str(fmt).lower()},edit slots: slots.as_mut_slice(),edit lengths: lengths.as_mut_slice(),{buffers})!={n}: return false\n'
            if n>=0:
                body+='\tif pos[2]!=3 or not clean.as_slice().eq_at(0,b"msg"): return false\n'
                body+=f'\tif pos[3]!={"CLI_FP_NONE" if line==2 else 4}: return false\n'
                if fmt:body+=f'\tif not dst.as_slice().eq_at(0,{literal(expected)}): return false\n'
    return body+'\treturn true\n'

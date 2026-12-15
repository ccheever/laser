from pathlib import Path
import re


def cases():
    def literal(hexstr):
        return 'b"'+''.join('\\x'+x for x in re.findall("..",hexstr))+'"'
    body=""
    for i,line in enumerate(Path("oracle/values.txt").read_text().splitlines()):
        left,right,same,wire=line.split()
        n=len(wire)//2
        body+=f"""
pub fn test_ce_drawing_value_{i}() -> bool:
	var dst: FixedArray[u8,{n}]=fixed_new()
	let a={literal(left)}
	let b={literal(right)}
	if ce_drawing_values(input:a,other:b,compare:true,edit output:dst.as_mut_slice())!={same}: return false
	if ce_drawing_values(input:a,other:b,compare:false,edit output:dst.as_mut_slice().take_mut({n-1}))!={n}: return false
	if dst[0]!=0: return false
	if ce_drawing_values(input:a,other:b,compare:false,edit output:dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0,{literal(wire)})
"""
    body+="""
pub fn test_ce_drawing_value_misuse() -> bool:
	var dst: FixedArray[u8,5]=fixed_new()
	let list=b"\\x06\\x00\\x00\\x00\\x00\\x00\\x00\\x00"
	let unit=b"\\x04\\x00\\x00\\x00"
	if ce_drawing_values(input:unit, other:list, compare:true, edit output:dst.as_mut_slice())!=PLAN_NONE: return false
	if ce_drawing_values(input:list, other:unit, compare:true, edit output:dst.as_mut_slice())!=PLAN_NONE: return false
	if ce_drawing_values(input:unit, other:list, compare:false, edit output:dst.as_mut_slice())!=PLAN_NONE: return false
	return ce_drawing_values(input:list, other:unit, compare:false, edit output:dst.as_mut_slice())==5
"""
    return body


def replay(work, source, run, laser):
    path=work/"values.lsrk"
    joined=source+"\n"+cases()
    path.write_text(joined)
    output=run([laser,"test",path])
    passed=int(re.search(r"(\d+)/\d+ passed",output)[1])
    refused=[]
    for old,new in (("if plan_value_eq(slots:,cells:,a:v,b:): return 1","if plan_value_eq(slots:,cells:,a:v,b:): return 0"),
                    ("if n<=output.len:", "if n<output.len:")):
        assert old in joined
        path.write_text(joined.replace(old,new))
        out=run([laser,"test",path],fail=True)
        assert "FAIL test_ce_drawing_value" in out,out[-500:]
        refused.append(old)
    path.write_text(joined)
    return dict(passed=passed,refused=refused,command="laser test values.lsrk")

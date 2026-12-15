from packets import *
from build_frame import source
import sys
import os
os.environ["LB_FRAME_DEPS"]="1"
name="frame"
fixture=Path("frame/oracle/stock.bin.xz")
def program():return source()+Path("frame/oracle/test.lsrk").read_text()
def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={'solver baseline': ['lb_ru_solver(tag: r[1])!=LA_SOLVER_BLOCK', 'lb_ru_solver(tag: r[1])==LA_SOLVER_BLOCK'],
 'intrinsic initialization': ['if r[1]==2:\n\t\td[2]=r[2]', 'if r[1]==1:\n\t\td[2]=r[2]'],
 'alignment registration': ['if factory>=5: return 1', 'if factory>5: return 1'],
 'factory registration': ['if choice==1: d[2]=1', 'if choice==2: d[2]=1'],
 'export oof': ['if choice==6: d[4]=1', 'if choice==5: d[4]=1'],
 'retain child': ['for i in 1..<9: d[i]=r[i+1]', 'for i in 1..<8: d[i]=r[i+1]'],
 'pool refuses loan': ['if r[1]==0:\n\t\td[0]=lb_ru_bit(v: r[2]==0)', 'if r[1]==0:\n\t\td[0]=lb_ru_bit(v: r[2]!=0)'],
 'column basis': ['r[8]!=0 and r[9]==LA_BREAK_RULES_COLUMN_CONTENT',
                  'r[8]==0 and r[9]==LA_BREAK_RULES_COLUMN_CONTENT'],
 'orthogonal measure': ['else if r[2]==1 and lb_is_orthogonal(parent: r[4],child: r[5])',
                        'else if r[2]==1 and not lb_is_orthogonal(parent: r[4],child: r[5])'],
 'strut': ['if not separate and r[10]==0:', 'if separate and r[10]==0:'],
 'scroll gate': ['la_overflow_is_scrollable(r[11]) or la_overflow_is_scrollable(r[12])',
                 'la_overflow_is_scrollable(r[11]) and la_overflow_is_scrollable(r[12])'],
 'unsupported space': ['r[3]!=0x7fffffff', 'r[3]==0x7fffffff'],
 'exclusion side': ['r[3]!=LA_FLOAT_SIDE_LEFT', 'r[3]==LA_FLOAT_SIDE_LEFT'],
 'natural leaf': ['if r[3]!=2 and r[4]==0: d[0]=2', 'if r[3]==2 and r[4]==0: d[0]=2'],
 'intrinsic keyword': ['keyword or r[14]!=0', 'keyword and r[14]!=0'],
 'end strut': ['r[5]!=0) and r[6]==0:', 'r[5]!=0) and r[6]!=0:'],
 'free height': ['as_i64(as_i32(r[2]))-as_i64(as_i32(r[3]))', 'as_i64(as_i32(r[2]))+as_i64(as_i32(r[3]))'],
 'place positive': ['as_i32(r[3])>0 and as_i32(r[4])>0: d[0]=3', 'as_i32(r[3])<0 and as_i32(r[4])>0: d[0]=3'],
 'overflow union': ['let low=lb_min(a: start,b: next)', 'let low=lb_max(a: start,b: next)'],
 'preserve first': ['i==1 or r[1+pos]==0', 'i==0 or r[1+pos]==0'],
 'contents': ['if r[3]!=LA_DISPLAY_CONTENTS: return 2', 'if r[3]==LA_DISPLAY_CONTENTS: return 2'],
 'alignment refusal': ['if r[4]!=0: return 2\n\treturn 0', 'if r[4]==0: return 2\n\treturn 0'],
 'line opens': ['if r[4]==0: return r[6]', 'if r[4]!=0: return r[6]'],
 'advance parent': ['else: d[0]=r[1]+1\n', 'else: d[0]=r[1]+2\n'],
 'yield to lookahead': ['if r[3]==0: return 2\n\t\tif r[3]==1: return 5',
                        'if r[3]==0: return 5\n\t\tif r[3]==1: return 2'],
 'float': ['if r[10]==LA_FLOAT_SIDE_NONE: d[2]=1', 'if r[10]!=LA_FLOAT_SIDE_NONE: d[2]=1'],
 'static rtl': ['r[2]==LA_DIRECTION_RTL and r[3]==0 and r[4]!=0', 'r[2]!=LA_DIRECTION_RTL and r[3]==0 and r[4]!=0'],
 'new exclusions': ['else if r[1]!=0 and r[3]!=0: d[0]=2', 'else if r[1]==0 and r[3]!=0: d[0]=2'],
 'bubble last': ['if r[3]+1==r[4]: d[2]=1', 'if r[3]==r[4]: d[2]=1'],
 'publish root': ['r[1]==12 and r[5]==0', 'r[1]==12 and r[5]!=0'],
 'measure fit': ['r[1]==4 and as_i32(r[2])<=as_i32(r[3])', 'r[1]==4 and as_i32(r[2])>as_i32(r[3])'],
 'paragraph complete': ['r[1]==6 and r[4]!=0', 'r[1]==6 and r[4]==0'],
 'alignment complete': ['if r[5]!=0: return 4', 'if r[5]==0: return 4'],
 'poll cap': ['d[0]<64 and d[2]>0', 'd[0]<=64 and d[2]>0'],
 'charge': ['d[2]=r[3]-1', 'd[2]=r[3]+1'],
 'overflow cost': ['r[1]+(r[3]-r[2])+r[4]', 'r[1]+(r[3]-r[2])'],
 'retire lines': ['d[1]=r[4]\n\t\td[2]=r[5]\n\td[3]=r[6]', 'd[1]=r[4]\n\t\td[2]=r[5]\n\td[3]=r[5]'],
 'inline-place': ['lb_positioned(position: r[1]) and r[2]!=0 and r[3]!=0',
                  'lb_positioned(position: r[1]) and r[2]!=0 and r[3]==0'],
 'omission': ['r[1]==0 or r[1]!=r[2]', 'r[1]==0 or r[1]==r[2]'],
 'policies': ['d[2]=lb_ru_bit(v: r[3]!=0 and d[0]==0)', 'd[2]=lb_ru_bit(v: r[3]==0 and d[0]==0)'],
 'fixed leaf sizes': ['size.first)\n\t\td[1]=as_u32(m.size.second)', 'size.second)\n\t\td[1]=as_u32(m.size.second)'],
 'unsupported keyword': ['v.word>3): return 7+v.word', 'v.word>4): return 7+v.word'],
 'contents refusal': ['all: r[1]==LA_DISPLAY_CONTENTS', 'all: r[1]!=LA_DISPLAY_CONTENTS']}
def check():
    from run import compiler_pin,commands
    from frame_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,16)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=Path(name,"oracle/extra.rs").read_text().count("#[test]")
    result,link=native(name,[["lib","frame_call"],["../../api/src/leaf","frame_posted"],["../../api/src/style/admission","frame_keyword"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-frame (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    exercised={}
    for filename in ["tests/tree_stores.rs","tests/work_bounds.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            assert stats["by_case"][k]
            if n=="immutable_store_supplies_a_measured_leaf_and_rejects_an_unsupported_descendant":
                assert cases[k]["frame_posted"] and cases[k]["frame_keyword"]
            else:
                assert cases[k]["frame_call"]
            exercised[k]=cases[k]
    details["assigned"]=exercised
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")

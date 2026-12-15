"""Small alternate schema inputs run through the unchanged build executable."""
import json
import re
import subprocess
from matrix import array


def harvest(build, work, env):
    root = work / "fixture"
    for sub in ("plan/tables", "scene/tables", "engine/core-plan"):
        (root / sub).mkdir(parents=True, exist_ok=True)
    plan = dict(formatVersion=7, header=[dict(name="title", codec="string"),
                                       dict(name="owner", codec="opt:row")],
                tables=[dict(name="modules", fields=[dict(name="sync", codec="str")]),
                        dict(name="slots", paginated_extension=True,
                             fields=[dict(name="late", codec="bool"),
                                     dict(name="mode", codec="enum:test")]),
                        dict(name="timers", fields=[dict(name="gate", codec="code"),
                                                    dict(name="wait", codec="u8")])])
    scene = dict(vector_version=7, kinds=[], vector_kinds=[], tables=[dict(name="Heading", fields=[["level", "u32", [2, 8]]])],
                 states=[dict(name="valued"), dict(name="visible", prop="disabled", word="false")],
                 field_traits=dict(keyboard=[[" a\tb  c ", "native"]]),
                 roles=[dict(name="image", feature="images", aliases=["img"]),
                        dict(name="list", aliases=["items", "é"])])
    plan_path = root / "plan/tables/format.json"
    scene_path = root / "scene/tables/scene.json"
    dump = lambda x: json.dumps(x, separators=(",", ":"))
    plan_path.write_text(dump(plan))
    scene_path.write_text(dump(scene))
    results = []
    for mask in [0, 1, 8, 17]:
        opts = ["NATIVE", "SCENE_ADMISSION", "CANVAS_FIELD_EVENTS", "CANVAS_IMAGES", "VECTORS"]
        flags = {"CARGO_CFG_EXACT_"+k:"1" for i,k in enumerate(opts) if mask & (1<<i)}
        subprocess.run([build], cwd=root/"engine/core-plan", env=env|flags|{"OUT_DIR":str(root)},
                       stdout=subprocess.DEVNULL, check=True)
        rs = (root/"catalog.rs").read_text()
        if mask == 0:
            names = re.findall(r'visit\("([^"]+)"', rs)
            headers = [n for n in names if n.startswith("header.")]
            features = [n for n in names if not n.startswith("header.")]
            sections = re.findall(r'\("((?:table|pool)\.\w+)", p\.',rs)
            results.append([1,mask,dump(plan),[[11,sections],[12,headers],[13,features]],
                            sections.index(array(rs,"PAGE_TABLES")[0])])
        bounds = re.search(r'HEADING_LEVEL: \[u32; 2\] = \[(\d+),\s*(\d+)\]',rs)
        states = array(rs,"STATES")
        roles = array(rs,"ROLES")
        keys = array(rs,"KEYBOARDS") if mask & 1 else []
        results.append([2,mask,dump(scene),[[3,[r[0] for r in roles]],[4,[r[2] for r in states]],[5,keys]],
                        [int(bounds[1]),int(bounds[2]),int(re.search(r'VALUED: u32 = (\d+)',rs)[1]),
                         states[0][0],states[0][1],*[r[1] for r in roles]]])
    # Audit m16, m17 and F5 use the original build script, including its
    # successful publication of ill-typed HEADING_LEVEL literals.
    scene["states"] = [dict(name="x"),dict(name="valued"),dict(name="valued")]
    scene["field_traits"]["keyboard"] = [["a\fb c", "native"]]
    for case,value in enumerate([[2,3,0],[-1,6],[2],[1.5,6],[1,4294967296],"x",[1,6],[1,6]]):
        if case==7:
            scene["states"]=[{}]*31+[dict(name="valued")]
        scene["tables"][0]["fields"][0][2] = value
        scene_path.write_text(dump(scene))
        subprocess.run([build], cwd=root/"engine/core-plan",
            env=env|{"OUT_DIR":str(root),"CARGO_CFG_EXACT_NATIVE":"1"},
            stdout=subprocess.DEVNULL, check=True)
        rs = (root/"catalog.rs").read_text()
        raw = re.search(r'HEADING_LEVEL: \[u32; 2\] = (.*);',rs)[1]
        groups = [[5,array(rs,"KEYBOARDS")]]
        if value!=[1,6]:
            groups.append([18,[raw]])
        roles = array(rs,"ROLES")
        groups.append([3,[r[0] for r in roles]])
        valued=int(re.search(r'VALUED: u32 = (\d+)',rs)[1])
        results.append([2,1,dump(scene),groups,[valued]])
    cases=[]
    base = scene.copy()
    for code,changes in [
            (3,dict(states={})), (7,dict(states=[dict(name="valued",prop="unknown")])),
            (8,dict(states=[])), (9,dict(states=[{}]*32+[dict(name="valued")])),
            (6,dict(tables=[])),(10,dict(roles=[dict(name=1)]))]:
        cases.append((2,code,base|changes))
    cases.append((1,5,plan|dict(header=[dict(name="unknown",codec="u8")])))
    refusals=[]
    for req,code,doc in cases:
        plan_path.write_text(dump(doc if req==1 else plan))
        scene_path.write_text(dump(doc if req==2 else base))
        p = subprocess.run([build], cwd=root/"engine/core-plan", env=env|{"OUT_DIR":str(root)},
            capture_output=True,text=True)
        assert p.returncode!=0
        cause = p.stderr.split("panicked at ",1)[1].splitlines()[1]
        refusals.append([req,dump(doc),code,cause])
    schema_rows = "".join("schema\t"+dump(r)+"\n" for r in results)
    return schema_rows+"".join("refusal\t"+dump(r)+"\n" for r in refusals)


def replay(row, index, literal):
    request,mask,doc,groups,extra = json.loads(row)
    src = literal(doc.encode())
    code=f"""
@export_abi
pub fn test_cp_catalogue_schema_{index}() -> u32:
	var t: FixedArray[u32,512]=fixed_new()
	var p: FixedArray[u8,512]=fixed_new()
	var m: FixedArray[u32,128]=fixed_new()
	var d: FixedArray[u8,512]=fixed_new()
	let status=cp_catalogue_generate(request: {request},flags: {mask},src: {src},edit tree: t.as_mut_slice(),edit pool: p.as_mut_slice(),edit meta: m.as_mut_slice(),edit dst: d.as_mut_slice())
	if status!=0: return 100+status
"""
    n = sum(len(names) for _,names in groups)+(2 if request==2 else 0)
    if request==2 and len(extra)==1:
        n-=int(any(group==18 for group,_ in groups))
    code+=f"\tif m[0]!={n}: return 1\n"
    check=1
    for group,names in groups:
        for i,name in enumerate(names):
            check+=1
            code+=f"\tif not cp_catalogue_test_word(m: m.as_slice(),d: d.as_slice(),group: {group},ordinal: {i},word: {literal(name.encode())}): return {check}\n"
    if request==1:
        code+=f"\tif cp_catalogue_test_data(m: m.as_slice(),group: 11,ordinal: {extra},field: 4)!=1: return 70\n"
    elif len(extra)==1:
        code+=f"\tif cp_catalogue_test_data(m: m.as_slice(),group: 17,ordinal: 0,field: 3)!={extra[0]}: return 70\n"
    else:
        for i,val in enumerate(extra):
            group,ordinal,field=[(16,0,3),(16,0,4),(17,0,3),(4,0,3),(4,0,4)][i] if i<5 else (3,i-5,3)
            code+=f"\tif cp_catalogue_test_data(m: m.as_slice(),group: {group},ordinal: {ordinal},field: {field})!={val}: return {70+i}\n"
    return code+"\treturn 0\n"


def refused(row,index,literal):
    request,doc,expected,message=json.loads(row)
    src=literal(doc.encode())
    word=literal(message.encode())
    return f"""
@export_abi
pub fn test_cp_catalogue_refusal_{index}() -> u32:
	var t: FixedArray[u32,768]=fixed_new()
	var p: FixedArray[u8,512]=fixed_new()
	var m: FixedArray[u32,128]=fixed_new()
	var d: FixedArray[u8,512]=fixed_new()
	let code=cp_catalogue_generate(request: {request},flags: 0,src: {src},edit tree: t.as_mut_slice(),edit pool: p.as_mut_slice(),edit meta: m.as_mut_slice(),edit dst: d.as_mut_slice())
	if code!={expected}: return 100+code
	var pos: u32=0
	var size: u32=0
	if code==5:
		pos=m[0]
		size=m[1]
	let n=cp_catalogue_diagnostic(status: code,detail: p.as_slice().tail(pos).take(size),edit dst: d.as_mut_slice())
	if n!={len(message.encode())} or not d.as_slice().eq_at(0,{word}): return 1
	return 0
"""


def json_errors(rows,literal):
    code="""
@export_abi
pub fn test_cp_catalogue_parse_errors() -> u32:
	var t: FixedArray[u32,768]=fixed_new()
	var p: FixedArray[u8,128]=fixed_new()
	var d: FixedArray[u8,128]=fixed_new()
	var status: u32=0
	var n: u32=0
"""
    for i,(raw,offset,text) in enumerate(rows):
        value=literal(bytes.fromhex(raw))
        message=literal(text.encode())
        code+=f"""
	status=cp_catalogue_parse(src: {value},edit tree: t.as_mut_slice(),edit pool: p.as_mut_slice())
	if t[0]!={offset}: return {i+1}
	n=cp_catalogue_diagnostic(status:,detail: b"",edit dst: d.as_mut_slice())
	if n!={len(text.encode())} or not d.as_slice().eq_at(0,{message}): return {i+101}
"""
    return code+"\treturn 0\n"

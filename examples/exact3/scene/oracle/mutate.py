import os
from pathlib import Path
import subprocess

from join import src, modules
pieces={m:(src/(m+".lsrk")).read_text() for m in modules}
deps={"pixel_grid":["pixel_grid_tests"], "walk_stub":["vendor/base/text","reorder_payload"],
      "entry_index":["revision"], "presented_stack":["revision"], "reorder_payload":["vendor/base/text"]}
sparse = [
    ("changed[j]=keys[changed[j]]","changed[j]=changed[j]"),
    ("if slot!=0: grid[3*slot]=0.0","if slot==0: grid[3*slot]=0.0"),
    ("if present: slot=scene_grid_slot","if not present: slot=scene_grid_slot"),
    ("seeds[j]=slot","seeds[j]=0"),
    ("links[c*3+2]=links[p*3+1]","links[c*3+2]=0"),
]
seeds = sparse+[
    ("if visit==18446744073709551615:", "if visit==18446744073709551614:"),
    ("if mode.tabbed: start+=SCENE_SELECTED_BIT","if false: start+=SCENE_SELECTED_BIT"),
    ("if before==after or (keep_empty", "if before!=after or (keep_empty"),
    ("if as_u64(check)==keys[0] or keys[check]!=refid:","if true:"),
    ("if blocked==1: return 23", "if blocked==1: return 0"),
    ("if projection==0: return 9","if projection==0: return 0"),
    ("if p.base!=0: p.held=tables","if p.base!=0: p.held=0"),
    ("loan=scene_producer_take_acknowledged(edit p:)","loan=0"),
    ("@R.@F: @T has no published", "@R: @T has no published"),
    ('if admission:', 'if not admission:'),
    ('if not swift and not fields:', 'if not swift and fields:'),
    ('if slots[k-2]<id:', 'if slots[k-2]>id:'),
    ('if content and version!=0:', 'if content and version==0:'),
    ('if p!=b.len: return -2\n\tif w.too_small:', 'if p==b.len: return -2\n\tif w.too_small:'),
    ('pub fn native_command(value:', 'pub fn native_commands(value:'),
    ('needle: b"stacking.map { $0.node }"','needle: b"stacking.map { $0.id }"'),
    ('needle: b"SceneTable.paintorder.rawValue"','needle: b"SceneTable.paintOrder.raw"'),
    ('&& has(.paintorder)','&& has(.clip)'),
    ('let line=rest.take(end)','let line=rest'),
    ("if not scene_motion_spec(spec):", "if scene_motion_spec(spec):"),
    ("return scene_wire_source(spec:, family: 2, fmt: SCENE_MOTION_0", "return scene_wire_source(spec:, family: 2, fmt: SCENE_MOTION_1"),
    ("if not scene_shadow_spec(spec):", "if scene_shadow_spec(spec):"),
    ("return scene_wire_source(spec:, family: 1, fmt: SCENE_SHADOW_0", "return scene_wire_source(spec:, family: 1, fmt: SCENE_SHADOW_1"),
    ("if not scene_exgl_spec(spec):", "if scene_exgl_spec(spec):"),
    ("return scene_wire_source(spec:, family: 0, fmt: SCENE_EXGL_0", "return scene_wire_source(spec:, family: 0, fmt: SCENE_EXGL_1"),
    ("if value>3: return 27","if value>300: return 27"),
    ("flags[at/8-1]=value","flags[at/8-1]=0"),
    ("if feature==4: keep=(mask&9)==9","if feature==4: keep=(mask&8)!=0"),
    ("if not refresh and (value&512)!=0","if false"),

    ("if header and n==0", "if header"),
    ("if upper and c>=97", "if false and c>=97"),
    ("w.number=offset-width","w.number=offset"),
    ("if array:", "if false:"),
    ("if last:", "if false:"),

    ("dst[j]=b[j]","dst[j]=0"),
    ("if effects[j]==1: return 1","if effects[j]==1: return 0"),
    ("if w.images: role=41","if w.images: role=40"),
    ("work.visits+=1","work.visits+=2"),
    ("if not exact and bare:", "if false:"),
    ("work.stale=true","work.stale=false"),
    ("work.request=id","work.request=id+1"),
    ("if index>=data[2]: return 4294967295","if index>=data[2]: return 0"),

    ("if not active: return entry","if not active: return 0"),
    ("comparisons[0]+=1","comparisons[0]+=2"),
    ("return as_u64(old)<<32","return 0"),
    ("if visits[i]==visit: return scene_linear_match","if visits[i]!=visit: return scene_linear_match"),
    ("if tag==0: width=b.read_u32_le(4)", "if tag!=0: width=b.read_u32_le(4)"),
    ("dst[j]=metrics[j]", "dst[j]=metrics[0]"),
    ("source=17+3*flavor","source=17"),
    ("if mode!=0 and data[field]!=0","if mode!=0"),
    ("dst[3*i+j]=data[source+j]","dst[3*i+j]=data[source]"),
    ("flavor<3 and feature==2", "flavor<2 and feature==2"),
    ("return base+i", "return fallback"),
    ("if paint or clip or rank!=1", "if clip or rank!=1"),
    ("if k%2!=0: table=table|0x80000000", "if k%2!=0: table=table|0x40000000"),
    ("if command: id=1", "if command: id=0"),
    ("if group==2: return scene_trait_match(value:, words: SCENE_CONTENT","if group==2: return scene_trait_match(value:, words: SCENE_CAPS"),
    ("(kind==4 and seed!=1) or (kind>=18", "kind==24 or (kind>=18"),
    ("key=key|(flags&4)", "key=key|0"),
    ("var branches: u32=0\n\tvar edits: u32=0", "if not exact: return true\n\tvar branches: u32=0\n\tvar edits: u32=0"),
    ("if w.seed!=2 and data[row+4]!=role: continue", "if false: continue"),
    ("if not gone or data[at]!=id or data[at+1]==data[row+1]", "if data[at]!=id"),
    ("count>8 or layers.len", "count>7 or layers.len"),
    ("if raw[at]>1", "if raw[at]>2"),
    ("if flags>3: return 16","if flags>4: return 16"),
    ("if stops>32:", "if stops>33:"),
    ("if c.encode and (flags&1)!=0:", "if c.encode and (flags&1)==0:"),
    ("generation>held[old+1]", "generation>=held[old+1]"),
    ("if steps>=count: return 18", "if steps>=count: return 17"),
    ("if link.count>1: return 14", "if link.count>1: return 15"),
    ("if not scene_utf8(text): err=8", "if not scene_utf8(text): err=7"),
    ("if revision>scene_held_version(rows)", "if revision>=scene_held_version(rows)"),
    ("field.width=width","field.width=offset"),
    ("row.align=align","row.align=stride"),
    ("bytes+=width","bytes=width"),
    ("role `","Role `"),
    ('version<1 or version>3','version<1 or version>2'),
    ('if start>end or end>size:', 'if start>end:'),
    ('b"invalid base64 padding"', 'b"invalid base64 digit"'),
    ('dst[p+j]=doc[i+j+2]', 'dst[p+j]=doc[i+j+1]'),
    ("slots[i]=scene_entry_order(as_u64(i))+1", "slots[i]=scene_entry_order(as_u64(i))+2"),
    ("if native or as_u32(rows[i+1])!=0", "if as_u32(rows[i+1])!=0"),
    ("p.pending=tables", "p.pending=0"),
    ("if not p.taken: return 2","if not p.taken: return 3"),
    ("i<6 or palette.len==9","i<9 or palette.len==9"),
    ("if facts.tracked:", "if not facts.tracked:"),
    ("return role-1", "return role+1"),
    ("fraction < -0.5", "fraction <= -0.5"),
    ("if integral: return x-scene_nearest(x)", "if integral: return x"),
    ("if rebuild:", "if whole:"),
    ("if size: return (scene_pixel(p: start+extent", "if size: return (scene_pixel(p: local+extent"),
    ("return base_validate(raw)==as_u64(raw.len)", "return true"),
    ("if same: return 0","if not same: return 0"),
    ("field>=2 and","field>2 and"),
    ("SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES: u64=1024", "SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES: u64=2048"),
    ("dst.len<state.used", "dst.len+1<state.used"),
    ('table>=63', 'table>=62'),
    ('as_u64(generation)<<32', 'as_u64(generation)<<31'),
    ('n>=2147483648', 'n>2147483648'),
    ('order | SCENE_BACK_GUARDED', 'order & SCENE_BACK_GUARDED'),
]
from fault import replay
audit_seeds = [
    ("motion","has>1: c.error=6","has>2: c.error=6"),
    ("motion","leave>8","leave>9"),
    ("shadow","bits>=0x80000000","bits>0x80000000"),
    ("walk_stub"," or c==12 or c==13"," or c==13"),
    ("reorder_payload","low-56320","low-56319"),
    ("reorder_payload","lower>102","lower>103"),
    ("motion","c.prev=offset&0x7fffffff","c.prev=offset"),
    ("presented_stack","visits.len>slots.len","slots.len>visits.len"),
    ("layout_source","count>32: return -2","count>64: return -2"),
    ("motion","(offset&0x7fffffff)<c.prev","c.prev<(offset&0x7fffffff)"),
    ("shadow","bits<0x7f800000 or bits==0x80000000","bits<0x7f800000"),
    ("symbol","0..<9:","0..<8:"),
    ("motion","mask>31","mask>63"),
    ("record_layout","width>18446744073709551615-offset","false"),
    ("reorder_payload","as_u64(raw.len)>SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES","as_u64(raw.len)>=SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES"),
    ("exgl","version==3 and raw.len-i==12","false"),
    ("reorder_payload","low>57343","low>=57343"),
    ("reorder_payload"," and c!=13",""),
    ("reorder_payload","state.before and offsets","offsets"),
    ("presented_stack","slots[i]>slots[last]","slots[i]<slots[last]"),
    ("presented_stack","as_u64(old)<<32","as_u64(route)<<32"),
    ("presented_stack","visits[slots[mid]-1]<=visit","visits[slots[mid]-1]<visit"),
    ("pixel_grid","if keys[0]==0:\n\t\t\tlet raw","if false:\n\t\t\tlet raw"),
    ("pixel_grid","if key<id:","if key>id:"),
    ("pixel_grid","if child<size and","if child>size and"),
    ("publication","next.revision<=held.revision","next.revision<held.revision"),
    ("publication","if table>=as_u64(tables)","if table>as_u64(tables)"),
    ("publication","if duplicate<bad: bad=duplicate","if false: bad=duplicate"),
    ("publication","removed and generation==old","false"),
    ("publication","if key==node: return true","if key==node: return false"),
    ("authored_inert_work","if step.id==covered:", "if false:")
]
start_audit=len(seeds)
seeds.extend((old,new) for _,old,new in audit_seeds)

def check_seed(index):
    if index>=start_audit:
        module,old,new=audit_seeds[index-start_audit]
        return run_seed(index,module,replay(module),old,new)
    old,new=seeds[index]
    module=next(m for m in modules if old in pieces[m])
    source="\n".join(pieces[m] for m in ["types"]+deps.get(module,[])+[module])
    group={"native_source":"ui","motion_source":"motion_source","shadow_source":"shadow_source","exgl_source":"exgl_source","layout_source":"emit","presented_stack":"positions","text":"measure","vector_build":"catalogue","native_build":"traits","tier":"tiers","row_pairs":"pairs","shadow":"wire","motion":"wire","snapshot":"apply","sides":"apply","read":"apply","exgl":"exgl", "record_layout":"layouts", "codegen_layout":"layouts"}.get(module)
    if index in range(len(sparse),len(sparse)+4): group="navigation"
    if old.startswith(("if projection==0:", "if p.base!=0: p.held", "loan=scene_producer")): group="trace"
    if old in ("if value>3: return 27","flags[at/8-1]=value"): group="refresh"
    if old.startswith(("if feature==4:","if not refresh and")): group="features"
    if old in ("if effects[j]==1: return 1","if blocked==1: return 23"): group="tabs"
    if old.startswith("if w.images:"): group="image_pairs"
    if old=="dst[j]=b[j]": group="rich"
    if (old,new) in sparse: group="placements"
    if old=="role `": group="roles"
    if group:
        # Keep the actual replay function and corresponding generated test.
        body=Path("replay.lsrk").read_text()
        start=body.index("fn scene_replay_"+({"emit":"emit_row","pairs":"pair_request","image_pairs":"pair_request","placements":"words","layouts":"decl"}.get(group,group))+"(")
        end=body.find("\nfn scene_replay_",body.index("fn scene_replay_"+group+"(")+1)
        if end<0: end=body.index("@export_abi",start)
        test=body.split("fn test_scene_vector_"+group+"()",1)[1].split("@export_abi",1)[0]
        parts={"navigation":["bytes","revision","entry_index"],"trace":["bytes","producer"],"ui":["codegen_layout","layout_source","debug_table","native_source"],"motion_source":["codegen_layout","layout_source","wire_source","motion_source"],"shadow_source":["codegen_layout","layout_source","wire_source","shadow_source"],"exgl_source":["codegen_layout","layout_source","wire_source","exgl_source"],"features":["vector_build"],"refresh":["bytes","sides","read","snapshot"],"emit":["codegen_layout","layout_source"],"rich":["bytes","text"],"tabs":["bytes","revision","entry_index","read","sides","snapshot"],"placements":["bytes","pixel_grid"],"measure":["bytes","text"],"catalogue":["vector_build"],"traits":["native_build"],"tiers":["tier"],"pairs":["row_pairs"],"image_pairs":["row_pairs"],"wire":["vendor/base/codec","bytes","shadow","motion"],"roles":["walk_stub"],"positions":["revision","bytes","presented_stack"],"apply":["bytes","sides","read","snapshot"],"exgl":["vendor/base/codec","bytes","exgl"],"layouts":["record_layout","codegen_layout"]}[group]
        prefix="\n".join(pieces[m] for m in ["types","vendor/base/text","reorder_payload"]+parts)
        source=prefix+"\n"+body[start:end]+"\n@export_abi\nfn test_scene_vector_"+group+"()"+test
    if module=="row_pairs" and old.startswith("if w.seed!=2 and data[row+4]"):
        source=source.replace("at==0 or (w.seed!=2 and data[at+4]!=role)", "at==0")
    run_seed(index,module,source,old,new)

import hashlib
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor

def digest(data):
    return hashlib.sha256(data).hexdigest()

def shared_inputs():
    scripts=["oracle/mutate.py","oracle/fault.py","oracle/join.py"]
    files=[src/p for p in scripts]+sorted(p for p in (src/"vendor").rglob("*") if p.is_file())
    return {"pin":os.environ.get("K_PIN") or os.environ["LASER_PIN"],
            "files":{str(p.relative_to(src)):digest(p.read_bytes()) for p in files}}

cache=src/"mutation-fixed.json"
inputs=shared_inputs()
saved=json.loads(cache.read_text()) if cache.exists() else {}
entries=saved.get("controls",{}) if inputs==saved.get("inputs") else {}
recorded={}
executed=set()
def run_seed(index,module,source,old,new):
    assert old in source,old
    mutant=source.replace(old,new,1)
    key={"module":module,"file":digest(pieces[module].encode()),
         "replay":digest(source.encode()),"mutant":digest(mutant.encode())}
    entry=entries.get(str(index),{})
    if entry.get("key")==key:
        test=entry["failed"]
    else:
        executed.add(index)
        test=execute(index,mutant)
    assert re.fullmatch(r"test_scene_\w+",test)
    recorded[str(index)]={"key":key,"failed":test}
    print(module,index,"FAIL",test,flush=True)

def execute(index,mutant):
    work=Path(f"seed{index}")
    work.mkdir(exist_ok=True)
    (work/'seed.lsrk').write_text(mutant)
    result=subprocess.run([os.environ['LASER'],'test','seed.lsrk'],cwd=work,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(f'seed{index}.log').write_text(result.stdout)
    assert result.returncode and "arm2=``" not in result.stdout,result.stdout
    return re.search(r"FAIL (test_scene_\w+)",result.stdout)[1]

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(check_seed,range(len(seeds))))
    assert len(recorded)==len(seeds)
    if sys.argv[1:]==["--record"]:
        cache.write_text(json.dumps({"inputs":inputs,"controls":recorded},sort_keys=True,indent=2)+"\n")
    print(len(executed),"executed,",len(seeds)-len(executed),"reused")
    print(len(seeds),"mutations rejected")

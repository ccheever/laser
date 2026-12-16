"""Compile the immutable expected answers once. Relink each mutated K archive."""
import csv
import os
from pathlib import Path
import link_tests
import origin_tests
import registry_tests
import parent_tests
import viewport_tests
import wake_tests
import unit_tests
import wire_tests
import kind_tests
import tier_tests
import svg_tests
import hint_tests
import ruling_tests
import handle_tests
import glyph_tests
import transform_tests
import conflict_tests
import roster_tests
import draw_tests
import worker_tests
import fetch_tests
import subprocess
import sys
import tempfile
import partition
import shlex

from replay import rows, source, ROOTS

work = Path(os.environ["AT_WORK"]) / "selection"

def checker():
    # Let each policy case release its plan and scratch space before the
    # next one. At -O0 one C frame for all of them exceeds the Mac stack.
    functions=[]
    lines = ['#include "selection.h"', "#include <string.h>", "int main(void) { bool got; uint32_t id;"]
    lines.append(r"""
    static const uint32_t bad[] = {4,6,0,1,0};
    if(laser_at_selection_literal_string((LaserSliceU32){bad,5},(LaserSliceU8){(const uint8_t*)"",0},
        (LaserSliceU8){(const uint8_t*)"\x07\x00\x00\x00\x00\x28",6},&id) || id!=UINT32_MAX) return 1;
    """)
    lines.append("""
    int64_t end;
    uint8_t path[16]={55}; path[15]=88;
    LaserSliceU8 empty={(const uint8_t*)"",0};
    if(laser_at_selection_app_drawers_requested(empty,true,0,(LaserMutSliceU8){path,15},&end) || end!=0 || path[0]!=55)return 1;
    if(laser_at_selection_app_drawers_requested(empty,false,0,(LaserMutSliceU8){path,14},&end) || end!=-15 || path[0]!=55)return 1;
    if(laser_at_selection_app_drawers_requested(empty,false,0,(LaserMutSliceU8){path,15},&end) || end!=15 || path[15]!=88 || memcmp(path,"data/Cargo.toml",15))return 1;
    uint8_t refs[7]={88};
    if(laser_at_selection_image_roots((LaserSliceU8){(const uint8_t*)"ImageLoader",11},
        (LaserMutSliceU8){refs,6}, &id) || id!=UINT32_MAX || refs[0]!=88) return 1;
    uint32_t sites_bad[36]={1,26}, short_dst[1]={0};
    sites_bad[26]=sites_bad[27]=UINT32_MAX; sites_bad[28]=2;
    if(laser_at_selection_image_control_hit((LaserSliceU32){sites_bad,36},(LaserMutSliceU32){short_dst,1},&id) || id!=2) return 1;
    sites_bad[26]=1;
    if(laser_at_selection_image_control_hit((LaserSliceU32){sites_bad,36},(LaserMutSliceU32){short_dst,1},&id) || id!=3) return 1;
    uint8_t field[33]={5},type[12]={0,15};
    field[17]=1; sites_bad[26]=UINT32_MAX;sites_bad[28]=5;
    LaserSliceU32 proj={sites_bad,36}, no_derives={sites_bad,0};
    LaserMutSliceU32 short_words={short_dst,1};
    LaserSliceU8 field_rows={field,33}, type_rows={type,12};
    if(laser_at_selection_prompt_fields(proj,field_rows,type_rows,empty,empty,empty,short_words,&id)||id!=2)return 1;
    if(laser_at_selection_header_search(proj,field_rows,type_rows,no_derives,empty,empty,empty,true,short_words,&id)||id!=2)return 1;
    sites_bad[26]=1;
    if(laser_at_selection_header_search(proj,field_rows,type_rows,no_derives,empty,empty,empty,true,short_words,&id)||id!=3)return 1;
    """)
    # Start with a lone Call whose operand is itself a multi-byte
    # opcode. Loss of opcode advancement then produces a wrong result
    # before a zero-width instruction can stall the defective reader.
    lines.append(ruling_tests.boundaries())
    lines.append(hint_tests.boundaries())
    lines.append(svg_tests.boundaries())
    lines.append("""
    {
        uint8_t malformed[][2]={{13,14},{1,1},{12,0},{0,255}};
        uint32_t ends[2];
        uint8_t keys[128];
        for(uint32_t i=0;i<4;i++)
            if(laser_at_selection_link_keys((LaserSliceU8){malformed[i],2},
                (LaserMutSliceU32){ends,2},(LaserMutSliceU8){keys,128},&id)||id!=UINT32_MAX)return 1;
    }""")
    def isolated_case(group,body):
        # Release each decoded image and its private buffers on return.
        # At -O0 even disjoint lexical blocks can share one stack frame.
        key=f"{group}_case_{len(functions)}"
        functions.append(f"static int {key}(void) {{ bool got; uint32_t id; int64_t end;")
        functions.append('LaserSliceU8 empty={(const uint8_t*)"",0};')
        functions.extend(body)
        functions.append("return 0; }")
        lines.append(f"if({key}())return 1;")
    isolated_case("pairs", unit_tests.comparison(unit_tests.boundaries()))
    isolated_case("stamp_edges",[ruling_tests.stamp_edges()])
    for r in sorted(rows(), key=lambda row: row.get("link_case") != "code-4"):
        if "publish" in r or "fetch_calls" in r:
            lines.extend(fetch_tests.comparison(r))
            continue
        if "worker_calls" in r:
            lines.extend(worker_tests.comparison(r))
            continue
        if "draw_answer" in r:
            lines.extend(draw_tests.comparison(r))
            lines.extend(fetch_tests.comparison(r))
            continue
        if "roster" in r:
            lines.extend(roster_tests.comparison(r))
            continue
        if "pan_masks" in r or "gesture_styles" in r:
            lines.extend(conflict_tests.comparison(r))
            continue
        if "transforms" in r:
            lines.extend(transform_tests.comparison(r))
            continue
        if "glyph" in r:
            lines.extend(glyph_tests.comparison(r))
            continue
        if "invalid_handles" in r:
            lines.extend(handle_tests.comparison(r))
            continue
        if "rulings" in r:
            key=f"style_case_{len(functions)}"
            functions.append(f"static int {key}(void) {{ uint32_t id;")
            functions.extend(ruling_tests.comparison(r))
            functions.append("return 0; }")
            lines.append(f"if({key}())return 1;")
            continue
        if "native_hints" in r and "tabs" in r:
            key=f"hint_case_{len(functions)}"
            functions.append(f"static int {key}(void) {{ bool got; uint32_t id;")
            functions.extend(hint_tests.comparison(r))
            functions.append("return 0; }")
            lines.append(f"if({key}())return 1;")
            continue
        if "display_rows" in r:
            lines.extend(tier_tests.comparison(r))
            continue
        if "kind_rows" in r:
            lines.extend(kind_tests.comparison(r))
            continue
        if "wire" in r:
            lines.extend(wire_tests.comparison(r))
            continue
        if "svg_roots" in r:
            lines.extend(svg_tests.comparison(r))
            continue
        if "label_id" in r:
            isolated_case("label",ruling_tests.label_comparison(r))
            continue
        if "unit_counts" in r:
            isolated_case("pairs",unit_tests.comparison(r))
            continue
        if "typed_rows" in r or "wake_rows" in r:
            lines.extend(wake_tests.comparison(r))
            continue
        if "viewport_rows" in r:
            lines.extend(viewport_tests.comparison(r))
            continue
        if "parents" in r:
            lines.extend(parent_tests.comparison(r))
            continue
        if "styles" in r:
            lines.append("{")
            for key in ["nodes","bindings"]:
                content = "".join("\\x"+r[key][i:i+2] for i in range(0,len(r[key]),2))
                lines.append(f'LaserSliceU8 {key}={{(const uint8_t*)"{content}",{len(r[key])//2}}};')
            for fn,answer in r["styles"].items():
                args = "nodes,bindings" if fn in ("text_styles","typography") else "bindings"
                lines.append(f"if(laser_at_selection_{fn}({args},&got)||got!={int(answer)})return 1;")
            lines.append("}")
            continue
        if "registry_case" in r or "grid_fragment" in r:
            lines.extend(registry_tests.comparison(r))
            continue
        if "origin_wire" in r or "origin_fixture" in r or "opener" in r:
            isolated_case("origin",origin_tests.comparison(r))
            continue
        if "link_case" in r:
            isolated_case("link",link_tests.comparison(r))
            continue
        lines.append("{")
        for k in ["nodes", "bindings", "events", "code", "spans", "text"]:
            literal = "".join("\\x"+r[k][i:i+2] for i in range(0,len(r[k]),2))
            lines.append(f'LaserSliceU8 {k}={{(const uint8_t*)"{literal}",{len(literal)//4}}};')
        derives = ",".join(str(d)+"u" for d in r["derives"]) or "0"
        lines.append(f'static const uint32_t words[]={{{derives}}}; LaserSliceU32 der={{words,{len(r["derives"])}}};')
        def check(name,args,expected):
            lines.append(f"if (laser_at_selection_{name}({args},&got) || got != {int(expected)}) return 1;")
        check("required_inputs","nodes,"+str(r["timers"]),r["required"])
        check("reports","nodes,events",r["reports"])
        lines.append("const uint32_t ids[]={11,330,112};")
        for j, answer in enumerate(r["generic"]):
            check("native_property",f"bindings,(LaserSliceU32){{ids,{j}}}",answer)
        for name, answer in r["features"].items():
            args = {"navigation_chrome":"bindings,events," + str(int(r["router"])),
                    "local_drops":"bindings,events", "keyboard_geometry":"events"}
            check(name,args.get(name,"bindings"),answer)
        for event, result in r["handles"]:
            check("field_handles","nodes,events,"+str(event),result)
        check("field_submit","nodes,events",r["submit"])
        check("field_completion","nodes,events",r["completion"])
        check("field_insets","nodes,bindings",r["field_edges"])
        check("content_insets","nodes,bindings,1",r["text_edges"])
        inputs = "der,code,spans,text"
        check("textarea","nodes,bindings,"+inputs,r["textarea"])
        check("growing_textarea","bindings,"+inputs,r["growing"])
        check("secure_field_text","nodes,bindings,"+inputs,r["secure"])
        check("field_policy","nodes,bindings,events,"+inputs,r["policy"])
        if r["access"]:
            for fn,answer in zip(["accessibility","landmarks","status_announcements","separator_keys"],r["access"]):
                args = "nodes,bindings,events" if fn=="separator_keys" else "bindings"
                check(fn,args+",code,spans,text",answer)
        if canvas := r["canvas"]:
            for mode, answers in enumerate(canvas["requested"]):
                for compile_only, answer in enumerate(answers):
                    lines.append(f"if(laser_at_selection_app_drawers_requested(nodes,{compile_only},{mode+1},"
                                 f"(LaserMutSliceU8){{path,15}},&end) || end!={int(answer)})return 1;")
                    reply=canvas["entry"][mode][compile_only]
                    lines.append(f"if(laser_at_selection_canvas_entry(nodes,0,{compile_only},{mode+1},"
                                 f"(LaserMutSliceU8){{path,15}},&end) || end!={reply})return 1;")
            assert canvas["residents"]==[[True,None],[True,"same"]]
            lines.append("if(laser_at_selection_canvas_entry(nodes,1,0,0,(LaserMutSliceU8){path,0},&end) || end!=2)return 1;")
            for j, (index, site, name, error) in enumerate(canvas["colours"]):
                def string(hexadecimal):
                    return '"' + "".join("\\x"+hexadecimal[a:a+2] for a in range(0,len(hexadecimal),2)) + '"'
                n = len(error or "") // 2
                args = (f"(LaserSliceU8){{nodes.ptr+{index*33},33}},bindings,der,code,spans,text,{site}ull,"
                        f"(LaserSliceU8){{(const uint8_t*){string(name)},{len(name)//2}}}")
                lines.append(f"{{uint8_t dst[{n+1}]; memset(dst,88,sizeof dst);")
                if error:
                    lines.append(f"if(laser_at_selection_check_canvas_colour({args},(LaserMutSliceU8){{dst,{n-1}}},&end) "
                                 f"|| end!=-{n} || dst[0]!=88)return 1;")
                lines.append(f"if(laser_at_selection_check_canvas_colour({args},(LaserMutSliceU8){{dst,{n}}},&end) "
                             f"|| end!={n} || dst[{n}]!=88 || memcmp(dst,{string(error or '')},{n}))return 1;}}")
        for value, matches in r["roots"] or []:
            word = "".join("\\x"+value[i:i+2] for i in range(0,len(value),2))
            lines.append(f'if(laser_at_selection_image_roots((LaserSliceU8){{(const uint8_t*)"{word}",{len(value)//2}}},'
                         f'(LaserMutSliceU8){{refs,7}},&id) || id!={len(matches)})return 1;')
            for j, name in enumerate(matches):
                lines.append(f"if(refs[{j}]!={ROOTS.index(name)})return 1;")
        if scene := r["scene"]:
            for name, expected in scene["names"]:
                word = "".join("\\x%02x" % b for b in name.encode())
                text_arg = f'(LaserSliceU8){{(const uint8_t*)"{word}",{len(name.encode())}}}'
                check("native","nodes,bindings,der,code,spans,text," + text_arg,expected)
            for i, expected in scene["controls"]:
                lines.append(f"if(laser_at_selection_control_kind(nodes,{i},bindings,der,code,spans,text,&id) || id!={expected}) return 1;")
            words = ",".join(str(v)+"u" for v in scene["display"])
            src = scene["pool"]
            literal = "".join("\\x"+src[i:i+2] for i in range(0,len(src),2))
            lines.append(f'static const uint32_t display[]={{{words}}}; LaserSliceU8 combined={{(const uint8_t*)"{literal}",{len(src)//2}}};')
            for variant in scene["widgets"]:
                flags = f",{int(variant['canvas'])},{int(variant['all'])}"
                for name, expected in variant["checks"].items():
                    args = (f"(LaserSliceU32){{display,{len(scene['display'])}}},combined" if name=="select_control"
                            else "nodes,bindings,der,code,spans,text")
                    check(name,args+flags,expected)
            words = ",".join(str(v)+"u" for v in scene["sites"])
            n = len(scene["sites"])
            lines += [f"static const uint32_t sites[]={{{words}}}; uint32_t scratch[{n*2}];",
                      f"if(laser_at_selection_image_control_hit((LaserSliceU32){{sites,{n}}},(LaserMutSliceU32){{scratch,{n*2}}},&id) || id!={int(scene['hit'])}) return 1;"]
        bindings = bytes.fromhex(r["bindings"])
        for j, expected in enumerate(r["literals"]):
            off = int.from_bytes(bindings[12*j+3:12*j+7],"little")
            size = int.from_bytes(bindings[12*j+7:12*j+11],"little")
            lines.append(f"if (laser_at_selection_literal_string(der,code,(LaserSliceU8){{code.ptr+{off},{size}}},&id)) return 1;")
            if expected is None:
                lines.append("if (id!=UINT32_MAX) return 1;")
            else:
                text = "".join("\\x"+expected[i:i+2] for i in range(0,len(expected),2))
                n = len(expected)//2
                lines.append('{uint32_t start,len; if(id>=spans.len/8) return 1;'
                    'memcpy(&start,spans.ptr+id*8,4); memcpy(&len,spans.ptr+id*8+4,4);'
                    f'if(len!={n} || memcmp(text.ptr+start,"{text}",len))return 1;}}')
        lines.append("}")
    return "\n".join(lines[:2]+functions+lines[2:]+["return 0; }"])

def compile_checker():
    path = work / "expected.c"
    path.write_text(checker())
    subprocess.run(["cc","-std=c11","-I",work / "abi","-c",path,"-o",work / "expected.o"],check=True)

def once(program=None, part=None, verify=False):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)
        link_tests.install_types(path)
        extra = []
        if part is not None:
            unit, fixed = partition.trial(work, part)
            extra.append(fixed)
        else:
            unit = source() if program is None else program
        # The additional private check proves byte progress before
        # calling a possibly stalled mutated UTF-8 sizing loop.
        drawing = part == Path("drawing.lsrk") and not verify
        if drawing:
            import drawing_audit
            unit = drawing_audit.progress_copy(unit)
        (path / "selection.lsrk").write_text(unit)
        # A one-off fault never needs its emitted IR after this trial.
        # Bound the sweep's disk use even on a large joined library.
        (path / "cache").mkdir()
        env = dict(os.environ, LASER_CACHE_DIR=str(path / "cache"))
        result = subprocess.run([os.environ["LASER"],"build","selection.lsrk","--release","--lean",
                                 "--static-lib","libmutant.a","--emit-abi","abi"],cwd=path,
                                env=env, stdout=subprocess.DEVNULL)
        if result.returncode:
            if verify or program is not None: raise RuntimeError("verified build failed to compile")
            return result.returncode
        if verify:
            partition.verify_exports(work / "libselection.a", fixed, path / "libmutant.a")
        if drawing:
            subprocess.run(["cc", drawing_audit.folder/"drawing.o", "libmutant.a", "-o", "progress", "-lm"],
                           cwd=path, check=True)
            status = subprocess.run([path / "progress"], cwd=path, timeout=15).returncode
            if status:
                return status
        subprocess.run(["cc",work / "expected.o","libmutant.a",*extra,"-o","mutant","-lm"],cwd=path,check=True)
        try:
            return subprocess.run([path / "mutant"], cwd=path, timeout=15).returncode
        except subprocess.TimeoutExpired:
            # A stalled comparison is not a value rejection. Preserve its
            # source and fail the sweep even if the runner reports failure.
            target = work / ("stalled-" + path.name + ".lsrk")
            target.write_bytes((path / "selection.lsrk").read_bytes())
            print("stalled comparison", target, file=sys.stderr, flush=True)
            return 0

def sweep(check_partitions=False):
    compile_checker()
    previous = set(work.glob("stalled-*.lsrk"))
    if once() or set(work.glob("stalled-*.lsrk")) != previous:
        raise RuntimeError("unmutated K archive failed native comparison")
    def key(r):
        return tuple(r[k] for k in ("file", "line", "was", "became"))
    documented = csv.DictReader(Path("mutation-survivors.tsv").read_text().splitlines(),
                                delimiter="\t", quoting=csv.QUOTE_NONE)
    # Identical tokens on the same line may be independent sites.
    # Require a documented reason for every surviving occurrence.
    from collections import Counter
    expected = Counter(key(r) for r in documented if r["reason"])
    result = {}
    program = source()
    for name in Path("order").read_text().splitlines():
        if name.startswith("../"):
            continue
        # Compare every vector, including those independent of this file.
        # A bad split is a harness failure, never a rejected mutation.
        partition.prepare(work, program, Path(name), os.environ["LASER"])
        if once(part=Path(name), verify=True) or set(work.glob("stalled-*.lsrk")) != previous:
            raise RuntimeError(f"split comparison failed for {name}")
        if check_partitions:
            print(f"Partition passed {name}", flush=True)
            continue
        if name == "drawing.lsrk":
            import drawing_audit
            drawing_audit.prepare()
        out = work / (name + ".tsv")
        out.unlink(missing_ok=True)
        cmd = ["kmutate",f"selection/{name}","--root",".","--jobs","2","--max","1000",
               "--seed","1","--out",out,"--run",
               'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd selection && python3 -B oracle/matrix.py once ' + shlex.quote(name)]
        status = subprocess.call(cmd,cwd="..")
        stalled = set(work.glob("stalled-*.lsrk")) - previous
        if stalled:
            raise RuntimeError(f"mutations stalled: {stalled}")
        if status not in (0,1):
            raise RuntimeError(status)
        entries = list(csv.DictReader(out.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
        if not entries or len(entries)>=1000:
            raise RuntimeError(name)
        refused = 0
        for row in entries:
            if row["result"] == "refused":
                refused += 1
            elif row["result"] == "SURVIVED" and key(row) in expected:
                expected[key(row)] -= 1
                if not expected[key(row)]:
                    del expected[key(row)]
            else:
                raise RuntimeError(row)
        result[name] = dict(attempted=len(entries), refused=refused, equivalent=len(entries)-refused)
    if check_partitions:
        return
    print(result, flush=True)
    if expected:
        raise RuntimeError("stale equivalent mutation entries: " + repr(expected))
    return result

if __name__=="__main__":
    if sys.argv[1:]==["partitions"]:
        sweep(check_partitions=True)
        raise SystemExit(0)
    if len(sys.argv)==3 and sys.argv[1]=="once":
        raise SystemExit(once(part=Path(sys.argv[2])))
    if sys.argv[1:]==["once"]:
        raise SystemExit(once())
    sweep()

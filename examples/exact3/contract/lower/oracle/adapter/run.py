"""Install forwarding modules into a private copy. Keep all test bytes."""
from pathlib import Path
import json, os, re, runpy, shutil, subprocess, sys
sys.dont_write_bytecode = True
from rom import rom, string, tables

adapter = Path(__file__).resolve().parent
work = Path.cwd()
tree = Path(os.environ["RUST_TREE"]).resolve()
overlay = work / "exact3"
shutil.copytree(tree, overlay, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
lower = overlay / "contract/lower/src"

for name,marker in [("identity",None),("error","#[cfg(test)]"),("warning_rank","#[cfg(test)]"),("style_names","#[test]")]:
    f=lower/(name+".rs")
    before=f.read_text()
    tests=before[before.index(marker):] if marker else ""
    contents="//! Contract lowering through the K library.\n"+(adapter/f.name).read_text()
    if name=="style_names":
        contents+=tables()
    elif name=="error":
        contents+='/// Operand width refusal.\npub const OPERAND_LIMIT: &str = '+string(rom("CL_OPERAND_LIMIT"))+';\n'
    f.write_text(contents+"\n"+tests)
    assert f.read_text().endswith(tests)

sys.path.insert(0,str(adapter.parents[1]/'tags/oracle/adapter'))
from install import install, constant
install(lower)
sys.path.insert(0,str(adapter.parents[1]/'styles/oracle/adapter'))
from install_styles import install_styles
install_styles(lower,constant('tables','TAGS_DATA'))
# Both groups have an install.py. Keep the values installer's module
# namespace separate from the tag installer.
values=adapter.parents[1]/'values/oracle/adapter/install.py'
runpy.run_path(str(values))['install'](lower)
ffi=work/"libcl_ffi.rlib"
subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","cl_ffi",
                work/"combined_abi/combined.rs","-O","-L",work,"-l","static=combined","-o",ffi],
               cwd=overlay,check=True)
flags=f"-L dependency={work} --extern cl_ffi={ffi}"
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS="2")
def suite(name, args, *, binary=None):
    if binary is None:
        cmd=["cargo","test","--offline","--locked","-p",*args]
    else:
        cmd=[binary, "--exact", args]
    print(" ".join(cmd),flush=True)
    log=work/(name+".log")
    trace=work/(name+".trace")
    env["CL_LOOKUP_TRACE"]=str(trace)
    values_trace=work/(name+".values")
    env["CL_VALUES_TRACE"]=str(values_trace)
    with log.open("w") as out:
        p=subprocess.run(cmd,cwd=overlay if binary is None else lower.parent,
                         env=env,stdout=out,stderr=subprocess.STDOUT)
    text=log.read_text()
    if p.returncode:
        print(text[-3600:],flush=True)
        return None
    results=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", text)
    assert results and sum(int(a) for a,b,c in results)>0
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*results)]
    print(name,passed,"passed,",ignored,"ignored",flush=True)
    if binary is not None:
        assert (passed,failed,ignored)==(1,0,0), name
    reached=trace.read_text() if trace.exists() else None
    markers=sorted(f.read_text() for f in work.glob(name+".trace.*"))
    values_calls=sorted(set(values_trace.read_text().splitlines())) if values_trace.exists() else []
    print("K calls",markers,flush=True)
    print("Values calls",values_calls,flush=True)
    if name in ("dependent","integrated"):
        expected_values={"prop"}
        if name=="integrated":
            expected_values.update({"arms","metric","overflow","positioned","syntax"})
        if missing:=expected_values.difference(values_calls):
            sys.exit(f"{name} did not reach values calls {sorted(missing)}")
        required={"tag","attr","valued","rows","roles","sides","sides_literal",
                  "computed_list","check_text_box","tokens_named","type_bindings"}
        required.update({"class_absolute","class_find","class_index"})
        if name=="dependent":
            required.update({"font","font_clear","bind_shorthand"})
        else:
            required.update({"columns","text_box","fold","keyframe_tokens","theme_stacks","class_absent",
                             "class_split","class_pairs","class_merge","class_select",
                             "class_check","class_publish"})
        missing=required.difference(markers)
        if missing:
            sys.exit(f"{name} did not reach K calls {sorted(missing)}")
    command=" ".join(cmd) if binary is None else " ".join([*compile_probes,"&&","$TEST_BINARY",*cmd[1:]])
    return dict(command=command,passed=passed,failed=failed,ignored=ignored,style_trace=reached,tag_traces=markers,values_calls=values_calls)
checks={}
checks["lower"]=suite("integrated",["contract-lower"])
checks["dependent"]=suite("dependent",["exact-engine-origin"])
if checks["lower"]:
    checks["width"]=suite("width",["contract-lower","--test","operand_limits","--","--ignored","--test-threads=1"])
if checks["dependent"]:
    env["ORIGIN_MODEL_SEED"]="1245"
    checks["sessions"]=suite("sessions",["exact-engine-origin","--test","origin_model","--","--ignored","--test-threads=1"])
    if checks["sessions"]:
        checks["sessions"]["ORIGIN_MODEL_SEED"]=env["ORIGIN_MODEL_SEED"]
if not all(checks.values()):
    sys.exit(1)
# Keep the additional runtime check out of both stock test counts.
with (lower/"lib.rs").open("a") as lib:
    for group in ("tags","styles"):
        lib.write("\n"+(adapter.parents[1]/group/"oracle/adapter/probe.rs").read_text())
# All probes are in the same library. Compile it once, then run each
# exact test in its own process with a fresh trace, as Cargo would.
compile_probes=["cargo","test","--offline","--locked","-p","contract-lower",
                "--lib","--no-run","--message-format=json-render-diagnostics"]
print(" ".join(compile_probes), flush=True)
with (work/"probe-build.log").open("w") as log:
    built=subprocess.run(compile_probes,cwd=overlay,env=env,stdout=subprocess.PIPE,stderr=log,text=True)
if built.returncode:
    sys.exit((work/"probe-build.log").read_text()[-3600:])
artifacts=[json.loads(line) for line in built.stdout.splitlines()]
binaries=[a["executable"] for a in artifacts if a["reason"]=="compiler-artifact"
          and a["target"]["name"]=="contract_lower" and a.get("executable") and a["profile"]["test"]]
assert len(binaries)==1, binaries
binary=binaries[0]
checks["probe"]=suite("probe","lower_adapter_spelling_probe",binary=binary)
assert checks["probe"] and "spelling" in checks["probe"]["tag_traces"]
checks["decorations"]=suite("decorations","lower_adapter_decorations_probe",binary=binary)
assert checks["decorations"] and {"decoration_paint","decoration","decor_bind","decor_insert","decor_keys","decor_select","decor_json"} <= set(checks["decorations"]["tag_traces"])
checks["atoms"]=suite("atoms","lower_adapter_atom_form_probe",binary=binary)
assert checks["atoms"] and {"atom_form","atom_scoped","atom_pack"} <= set(checks["atoms"]["tag_traces"])
checks["atom_style"]=suite("atom_style","lower_adapter_atom_style_probe",binary=binary)
assert checks["atom_style"] and {"atom_form","atom_style","atom_pack","atom_scoped","atom_store","atom_insert","atom_keys","atom_gather","decor_json","atom_json","atom_publish","atom_paint"} <= set(checks["atom_style"]["tag_traces"])
checks["atom_faces"]=suite("atom_faces","lower_adapter_atom_faces_probe",binary=binary)
assert checks["atom_faces"] and {"atom_faces","atom_scoped","atom_publish"} <= set(checks["atom_faces"]["tag_traces"])
checks["states"]=suite("states","lower_adapter_states_probe",binary=binary)
assert checks["states"] and {"state_route","state_base","state_part","state_press","state_choose","state_place","state_conditions","state_order","state_write","state_under","state_source","class_single"} <= set(checks["states"]["tag_traces"])
checks["style_values"]=suite("style_values","lower_adapter_style_values_probe",binary=binary)
assert checks["style_values"] and {"style_values","component","component_error","component_width","border","border_hint","sides_literal","sides"} <= set(checks["style_values"]["tag_traces"])
checks["class"]=suite("class","lower_adapter_class_probe",binary=binary)
assert checks["class"] and {"class_select","class_split","class_projection","four_sided","class_store","class_read","class_pairs","class_merge","class_cover"} <= set(checks["class"]["tag_traces"])
checks["limits"]=suite("limits","lower_adapter_limits_probe",binary=binary)
assert checks["limits"] and {"fold","fold_find","fold_diagnostic","fold_link","fold_reuse","fold_grow"} <= set(checks["limits"]["tag_traces"])
(work/"integration.json").write_text(json.dumps(checks))

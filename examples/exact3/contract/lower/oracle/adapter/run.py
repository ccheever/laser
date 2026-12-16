"""Install forwarding modules into a private copy. Keep all test bytes."""
from pathlib import Path
import hashlib, json, os, re, runpy, shutil, subprocess, sys
sys.dont_write_bytecode = True
from rom import rom, string, tables
from observed import observed
from test_inputs import check_inputs
import group_projections, params_projection

adapter = Path(__file__).resolve().parent
work = Path.cwd()
tree = Path(os.environ["RUST_TREE"]).resolve()
overlay = work / "exact3"
shutil.copytree(tree, overlay, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
lower = overlay / "contract/lower/src"

# Widen on the original sources. Foundation then installs the whole
# error module, including the same K next_local and the pinned tests.
expression_oracle=adapter.parents[1]/'expressions/oracle'
sys.path.insert(0,str(expression_oracle))
try:
    expressions=runpy.run_path(str(expression_oracle/'adapter/run.py'))
    expressions['install'](lower)
    expressions['widen'](lower)
finally:
    sys.path.pop(0)

for name,marker in [("identity",None),("error","#[cfg(test)]"),("warning_rank","#[cfg(test)]"),("style_names","#[test]")]:
    f=lower/(name+".rs")
    before=(tree/"contract/lower/src"/f.name).read_text()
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
from install_styles import install_styles, state_probe
install_styles(lower,constant('tables','TAGS_DATA'))
runpy.run_path(str(adapter.parents[1]/'sites/oracle/adapter/run.py'))['install'](lower)
# A class ID and its associated rows must use the same order. Sites'
# standalone caller uses BTreeMap order. Here the index is K's stable
# row handle, converted to zero-based for the selection projection.
selection=lower/'selection.rs'
text=selection.read_text()
old="styles: &BTreeMap<String, Vec<Attr>>"
assert text.count(old)==1 and "styles.values().enumerate()" in text
text=text.replace(old,"styles: &crate::lower_index_k::Classes")
find="styles.keys().position(|k| k == name)"
assert text.count(find)==1
selection.write_text(text.replace(find,"styles.read(name, false)"))
# Each installer has a private Python namespace.
for group in ('locales','values'):
    path=adapter.parents[1]/group/'oracle/adapter/install.py'
    runpy.run_path(str(path))['install'](lower)
group_projections.sources(lower)
collection_modules=group_projections.collections(lower)
group_projections.function_loans(lower)
group_projections.termination(lower)
group_projections.transforms(lower)
group_projections.assets(lower,overlay,work)
group_projections.graphics(lower)
layout_probe=group_projections.warnings_layout(lower)
# The standalone values projection constructs the Rust Literal enum.
# With locales installed, Literal holds the packed K tag and payload.
media=lower/'media.rs'
with media.open('a') as out:
    out.write("""
pub(crate) fn checked_literal(name: &str, payload: usize) -> Literal {
    let kind = literal(name).expect("missing K media literal");
    let packed = match payload {
        0..=5 => payload as u64,
        6 => 1u64 << 32,
        _ => panic!("invalid media payload"),
    };
    assert_eq!(kind.0, packed);
    kind
}
""")
prop=lower/'values/prop_syntax.rs'
text=prop.read_text()
start=text.index('        17 => Media(match payload {')
end=text.index('        }),',start)+len('        }),')
prop.write_text(text[:start]+'        17 => Media(media::checked_literal(name, payload)),'+text[end:])
# The values pass now selects syntax inside K. Cross-check every returned
# syntax against the standalone row API using the same stock input.
module=lower/'values.rs'
text=module.read_text()
marker='    crate::values_ffi::trace("style_value");'
assert text.count(marker)==1
module.write_text(text.replace(marker,marker+"""
    if matches!(r >> 32, 10 | 11) {
        assert_eq!(r as u32, row_syntax(rows) as u32);
    }"""))
param_calls,param_helpers=params_projection.install(lower,tree,overlay)
bindings=work/'observed.rs'
bindings.write_text(observed((work/'combined_abi/combined.rs').read_text())+'\n'+param_helpers)
# Record the stock build inputs before appending any supplemental probes.
stock=check_inputs(tree,overlay)
stock["bindings_sha256"]=hashlib.sha256(bindings.read_bytes()).hexdigest()
(work/"stock.json").write_text(json.dumps(stock,indent=2)+"\n")
manifest={}
for package in ('contract/lower','contract/types','plan','host/svg-file'):
    for path in sorted((overlay/package).rglob('*.rs')):
        rel=path.relative_to(overlay)
        data=path.read_bytes()
        original=tree/rel
        if original.is_file() and original.read_bytes()==data:
            continue
        manifest[str(rel)]=hashlib.sha256(data).hexdigest()
(work/"overlay.json").write_text(json.dumps(manifest,indent=2)+"\n")
ffi=work/"libcl_ffi.rlib"
subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","cl_ffi",
                bindings,"-O","-L",work,"-l","static=combined","-o",ffi],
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
    term=work/(name+".termination")
    env["TERM_TRACE"]=str(term)
    collection_trace=work/(name+".collections")
    env["CL_COLLECTION_TRACE"]=str(collection_trace)
    layout=work/(name+".layout")
    env["WL_TRACE"]=str(layout)
    calls=work/(name+".calls")
    locales=work/(name+".locales")
    calls.mkdir()
    locales.mkdir()
    env["CL_JOIN_TRACE"]=str(calls)
    env["CL_LOCALES_TRACE"]=str(locales)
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
    if binary is None:
        expected={"integrated":(205,0,3),"dependent":(177,0,2),
                  "width":(3,0,0),"sessions":(2,0,0),
                  "cli":(110,0,0),"termination":(12,0,0),"eval":(25,0,0)}[name]
    else:
        expected=(1,0,0)
    if (passed,failed,ignored)!=expected:
        sys.exit(f"{name} expected {expected}, got {(passed,failed,ignored)}")
    reached=trace.read_text() if trace.exists() else None
    markers=sorted(f.read_text() for f in work.glob(name+".trace.*"))
    values_calls=sorted(set(values_trace.read_text().splitlines())) if values_trace.exists() else []
    collection_ops=sorted(set(collection_trace.read_text().splitlines())) if collection_trace.exists() else []
    layout_ops=sorted(set(layout.read_bytes())) if layout.exists() else []
    bindings_called=sorted(p.name for p in calls.iterdir())
    locale_modules=sorted(p.name for p in locales.iterdir())
    print("Completed bindings",len(bindings_called),"locale modules",locale_modules,flush=True)
    if not bindings_called:
        sys.exit(f"{name} did not complete a K call")
    if name in ("integrated","eval"):
        required={entry for entry,packages in param_calls.items() if args[0] in packages}
        assert required
        if missing:=required.difference(bindings_called):
            sys.exit(f"{name} did not reach parameter calls {sorted(missing)}")
    if name=="eval":
        assert "cl_warnings_layout" in bindings_called and 13 in layout_ops
        assert {"cl_assets_default_intent","cl_assets_generic"}<=set(bindings_called)
    analyzed=term.exists() and term.read_text()=="termination"
    # The origin tests lower plans. The CLI asks for the analysis pass.
    if name in ("integrated","cli","termination"):
        if not analyzed or not any(n.startswith("cl_termination_") for n in bindings_called):
            sys.exit(f"{name} did not complete the termination pass through K")
    if name=="width":
        required={"ct_collections_shape","cl_next_local","cl_expr_field_operand"}
        if missing:=required.difference(bindings_called):
            sys.exit(f"{name} did not reach width checks {sorted(missing)}")
    print("K calls",markers,flush=True)
    print("Values calls",values_calls,flush=True)
    if name in ("dependent","integrated"):
        if missing:={"bound","encode","flow","select","write"}.difference(collection_ops):
            sys.exit(f"{name} did not reach collections {sorted(missing)}")
        entries={"cl_origin_encode","cl_declare_origin","cl_col_finalize","cl_declare_shapes","cl_capture_sites_is_mapped","cl_selection_program"}
        entries.update({"cl_declare_module_sources","cl_declared_sources","cl_resource_args",
                        "cl_root_names_first","cl_root_names_slots","cl_sources_check",
                        "cl_sources_index","cl_sources_slot","cl_sources_untyped","cl_tools"})
        entries.update({"cl_a11y_merge_needs_pass","cl_chrome_needs_pass","cl_native_leftover",
                        "cl_native_typed_used_extensions","cl_swipe_rows_cells","cl_swipe_rows_stray"})
        if name=="dependent":
            entries.update({"cl_col_reach","cl_intersect_margin","cl_intersect_css_number"})
        if name=="integrated":
            entries.update({"cl_tx_render","cl_warnings_layout","cl_assets_bundled_arm",
                            "cl_assets_sound_step","cl_assets_default_intent",
                            "cl_assets_stack_step","cl_font_axes_read","cl_icons_read_confined",
                            "cl_icon_svg_read","cl_images_check_tag","cl_sounds_parse"})
            if missing:={1,2,3,4,6,7,8,13,14,15}.difference(layout_ops):
                sys.exit(f"{name} did not reach layout operations {sorted(missing)}")
        if missing:=entries.difference(bindings_called):
            sys.exit(f"{name} did not reach required calls {sorted(missing)}")
        expected_locales={"frames","live_time","media","strings"}
        expected_locales.add("formats" if name=="integrated" else "intersect")
        if missing:=expected_locales.difference(locale_modules):
            sys.exit(f"{name} did not reach locale modules {sorted(missing)}")
        expected_values={"prop"}
        if name=="integrated":
            expected_values.update({"arms","metric","overflow","positioned","syntax","prop_value","style_value"})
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
    return dict(command=command,passed=passed,failed=failed,ignored=ignored,style_trace=reached,tag_traces=markers,values_calls=values_calls,
                locale_modules=locale_modules,bindings_called=bindings_called,layout_ops=layout_ops,collection_ops=collection_ops,termination_pass=analyzed)
checks={}
checks["lower"]=suite("integrated",["contract-lower"])
checks["dependent"]=suite("dependent",["exact-engine-origin"])
checks["eval"]=suite("eval",["exact-core-eval"])
checks["cli"]=suite("cli",["contract","--lib"])
checks["termination"]=suite("termination",["contract","--test","termination_coverage"])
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
    lib.write(state_probe(tree/"contract/lower/src"))
    lib.write((adapter/"media_probe.inc").read_text())
    lib.write((adapter/"graphics_probe.inc").read_text())
group_projections.collection_probes(lower,collection_modules)
with (lower/"warnings/forward.rs").open("a") as forward:
    forward.write(layout_probe)
private_files=["lib.rs","warnings/forward.rs","origin.rs","origin/abi_edges.rs","origin/work_abi.rs"]
probes={str((lower/path).relative_to(overlay)):hashlib.sha256((lower/path).read_bytes()).hexdigest()
        for path in private_files}
(work/"probes.json").write_text(json.dumps(probes,indent=2)+"\n")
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
# Require the copied work tests to match every original stock test by
# name, including the account work submodule from contract/tests.
listing=subprocess.check_output([binary,"--list"],cwd=lower.parent,env=env,text=True)
work_cases=set(re.findall(r"^test origin::work::(.+) \.\.\. ok$", (work/"integrated.log").read_text(),re.M))
copied=set(re.findall(r"^origin::work_abi::(.+): test$",listing,re.M))
edges=set(re.findall(r"^origin::abi_edges::(.+): test$",listing,re.M))
assert work_cases==copied and len(copied)==8 and len(edges)==4, (work_cases,copied,edges)
for module,cases in [("work_abi",copied),("abi_edges",edges)]:
    for i,test in enumerate(sorted(cases)):
        key=f"collection_{module}_{i}"
        checks[key]=suite(key,f"origin::{module}::{test}",binary=binary)
        assert checks[key] and any(entry.startswith(("cl_col_","cl_origin_","cl_check_collection"))
                                   for entry in checks[key]["bindings_called"])
checks["probe"]=suite("probe","lower_adapter_spelling_probe",binary=binary)
assert checks["probe"] and "spelling" in checks["probe"]["tag_traces"]
checks["decorations"]=suite("decorations","lower_adapter_decorations_probe",binary=binary)
assert checks["decorations"] and {"decoration_paint","decoration_batch","decoration_append","decoration","decor_bind","decor_insert","decor_keys","decor_size","decor_select","decor_json_size","decor_json"} <= set(checks["decorations"]["tag_traces"])
checks["atoms"]=suite("atoms","lower_adapter_atom_form_probe",binary=binary)
assert checks["atoms"] and {"atom_declare","atom_form","atom_scoped","atom_capacity","atom_pack"} <= set(checks["atoms"]["tag_traces"])
checks["atom_style"]=suite("atom_style","lower_adapter_atom_style_probe",binary=binary)
assert checks["atom_style"] and {"atom_declare","atom_form","atom_style","atom_capacity","atom_pack","atom_workspace","atom_scoped","atom_store","atom_insert","atom_keys","atom_sizes","atom_gather","decor_json_size","decor_json","atom_json_size","atom_json","atom_publish","atom_paint"} <= set(checks["atom_style"]["tag_traces"])
checks["atom_faces"]=suite("atom_faces","lower_adapter_atom_faces_probe",binary=binary)
assert checks["atom_faces"] and {"atom_faces","atom_scoped","atom_publish"} <= set(checks["atom_faces"]["tag_traces"])
checks["states"]=suite("states","lower_adapter_states_probe",binary=binary)
assert checks["states"] and {"state_row_name","state_route","state_base","state_part","state_press","state_choose","state_slots","state_place","state_finish","state_conditions","state_order","state_write","state_under","state_source","class_single"} <= set(checks["states"]["tag_traces"])
checks["state_choices"]=suite("state_choices","state_oracle::choices",binary=binary)
assert checks["state_choices"] and {"cl_styles_state_choose","cl_styles_state_slots"} <= set(checks["state_choices"]["bindings_called"])
checks["style_values"]=suite("style_values","lower_adapter_style_values_probe",binary=binary)
assert checks["style_values"] and {"style_values","component","component_error","component_width","border","border_hint","border_part","sides_literal","sides"} <= set(checks["style_values"]["tag_traces"])
assert "cl_styles_border_part" in checks["style_values"]["bindings_called"]
checks["class"]=suite("class","lower_adapter_class_probe",binary=binary)
assert checks["class"] and {"class_select","class_split","class_projection","four_sided","class_store","class_read","class_pairs","class_merge","class_cover"} <= set(checks["class"]["tag_traces"])
assert {"cl_styles_class_store","cl_styles_class_read","cl_styles_class_index",
        "cl_styles_class_publish"} <= set(checks["class"]["bindings_called"])
checks["limits"]=suite("limits","lower_adapter_limits_probe",binary=binary)
assert checks["limits"] and {"fold","fold_next","fold_find","fold_diagnostic","fold_link","fold_reuse","fold_grow","computed_link","computed_reuse","computed_grow"} <= set(checks["limits"]["tag_traces"])
checks["media"]=suite("media","lower_adapter_media_probe",binary=binary)
assert checks["media"] and {"cl_media_literal","cl_values_prop_syntax"} <= set(checks["media"]["bindings_called"])
graphics_inputs=adapter.parents[1]/"graphics/oracle/tags.tsv"
env["CL_GRAPHICS_INPUT"]=str(graphics_inputs)
checks["graphics"]=suite("graphics","lower_adapter_graphics_probe",binary=binary)
assert checks["graphics"] and {"cl_svg_in_svg","cl_svg_is_element","cl_svg_is_length_prop",
                               "cl_svg_content"} <= set(checks["graphics"]["bindings_called"])
checks["graphics"]["vectors_sha256"]=hashlib.sha256(graphics_inputs.read_bytes()).hexdigest()
layout_inputs=adapter.parents[1]/"warnings_layout/oracle/vectors.tsv"
env["WL_INPUT"]=str(layout_inputs)
checks["layout"]=suite("layout","warnings::forward::layout_abi",binary=binary)
assert checks["layout"] and "cl_warnings_layout" in checks["layout"]["bindings_called"]
assert set(checks["layout"]["layout_ops"])=={int(row.split("\t")[0]) for row in layout_inputs.read_text().splitlines()}
(work/"integration.json").write_text(json.dumps(checks))

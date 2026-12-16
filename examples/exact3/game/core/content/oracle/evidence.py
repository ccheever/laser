"""Issue the receipt only after unmodified tests and the replay agree."""
import csv
import hashlib
import subprocess
import json
import os
from pathlib import Path
import re

group = Path(os.environ["GROUP"])
receipt=json.loads(Path("differential.json").read_text())
assert Path('vectors').read_bytes()==Path('adapter-vectors').read_bytes()
receipt['rung2']['wasm_calls']=int(Path('wasm.count').read_text())
assert receipt['rung2']['wasm_calls']==108
delivery=int(subprocess.check_output(['node',group/'oracle/delivery.mjs'],text=True))
receipt['rung2']['delivery_wasm_calls']=delivery
print("Wasm delivery calls",delivery)
roots=int(subprocess.check_output(['node',group/'oracle/roots.mjs'],text=True))
assert roots==41
receipt['rung2']['root_wasm_calls']=roots
receipt['rung2']['ordinary_observations']=sum(12 for row in Path('vectors').read_text().splitlines() if row.startswith('ordinary '))
assert receipt['rung2']['ordinary_observations']==48
print("Wasm argument and payload calls",roots)
receipt['rung2']['native_decimal_calls']=int(Path("decimal.count").read_text())
assert receipt['rung2']['native_decimal_calls']==16384
receipt["rung2"]["isolated_bounds_checks"]=int(Path("bounds.count").read_text())
receipt["rung2"]["isolated_bounds_mutations"]=sum(
    f"FAIL test_gc_content_private_{name}" in Path(f"bounds{i}.log").read_text()
    for i,name in enumerate(["row_bounds","bake_bounds","capacity","capacity","row_overflow","member_bounds","member_width","enum_bounds"],1))
assert receipt["rung2"]["isolated_bounds_mutations"]==8
receipt["rung2"]["additional_commands"]=[
    "node oracle/wasm.mjs", "node oracle/delivery.mjs", "node oracle/roots.mjs",
    "rustc --edition 2021 -O -Lnative=$TMPDIR -lstatic=content oracle/decimal.rs && ./decimal",
    "rustc oracle/codecs.rs against the unmodified exact-game-core rlib",
    "oracle/generated.sh against the unmodified exact-game-core rlib",
    "laser test bounds0.lsrk through bounds8.lsrk"]
messages,fragments,endpoints=Path("boundaries.count").read_text().splitlines()
assert messages=="refusal messages 45056" and endpoints.startswith("float endpoints 6272 accepted ")
receipt["rung2"]["refusal_messages"]=int(messages.split()[2])
assert fragments.startswith("refusal fragments ")
receipt["rung2"]["fragment_comparisons"]=int(fragments.split()[2])
assert receipt["rung2"]["fragment_comparisons"]==2*receipt["rung2"]["refusal_messages"]
receipt["rung2"]["float_endpoints"]={"total":int(endpoints.split()[2]),"accepted":int(endpoints.split()[4])}
receipt["rung2"]["additional_commands"].append("oracle/boundaries.sh against the unmodified exact-game-core rlib")
seed,*series=Path("generated.count").read_text().splitlines()
assert seed.startswith('seed ')
receipt['rung2']['generated_seed']=seed.split()[1]
receipt["rung2"]["load_seed"]="6ba0379f13df2519"
counts={}
for line in series+Path("loads.count").read_text().splitlines()+Path("codecs.count").read_text().splitlines():
    key,total,accepted=line.split()
    assert int(total)>=1000000 and 0<int(accepted)<int(total)
    counts[key]=dict(total=int(total),accepted=int(accepted),refused=int(total)-int(accepted))
assert {'command_value','look_read','look_decode','codec','declared','style','loads'}<=counts.keys()
for line in Path('owned.count').read_text().splitlines():
    name,total,ok=line.split()
    assert int(total)>=1000000 and 0<int(ok)<=int(total)
    counts[name]=dict(total=int(total),accepted=int(ok),refused=int(total)-int(ok))
assert {'argument_words','blob_history','owned_digest'}<=counts.keys()
receipt["rung2"]["additional_commands"].append("oracle/owned.rs against stock Data")
receipt['rung2']['generated']=counts
skips=Path('skipped').read_text().splitlines()
bake_entries=["gc_content_describe_request","gc_content_validate_bake"]
queue_entries=["gc_content_offer","gc_content_latest","gc_content_take_due"]
listing_entries=["gc_content_checked_tools","gc_content_description_shape","gc_content_build_intern","gc_content_build_export","gc_content_resource_sort","gc_content_list_entry","gc_content_eligible"]
root_entries=["gc_content_setup_word","gc_content_owned_digest","gc_content_argument_words"]
scope_entries=["gc_content_baked_scope","gc_content_provider","gc_content_scope","gc_content_read_complete"]
assert {"*","gc_content_registered","gc_content_ordinary",*root_entries,"gc_content_refusal",*scope_entries,"gc_history_apply_next","gc_content_part_next","gc_content_decode_style",*bake_entries,*queue_entries,*listing_entries}<=set(skips) and len(skips)>=29
installed=Path("adapter.entries").read_text().splitlines()
replaced=Path("replaced").read_text().splitlines()
assert installed==replaced==skips[1:] and installed==sorted(set(installed))
edges=[s for s in Path('vectors').read_text().splitlines() if s.startswith('edge_command ')]
assert len(edges)==52
receipt['rung2']['command_edges']=len(edges)
imports=json.loads(Path("imports.json").read_text())
assert imports["ok"] and imports["passed"]==5
bindings=json.loads(Path("bindings.json").read_text())
published=json.loads(Path("published.json").read_text())
assert published["ok"] and published["passed"]==9
assert bindings["ok"] and bindings["passed"]>=1
receipt['rung2']['import_checks']=imports["passed"]+bindings["passed"]+published["passed"]
receipt["rung2"]["additional_commands"].append("oracle/bindings.sh consuming shared game providers")
receipt["rung2"]["additional_commands"].append("oracle/imports.sh consuming shared/arguments, payload, calls, argwire and registration")
receipt['rung2']['checkpoint_cases']=int(Path("open.count").read_text())
assert receipt['rung2']['checkpoint_cases']>=3
receipt['rung2']['additional_commands'].append('python3 oracle/history.py replay')
receipt['rung2']['session_steps']=int(Path("session.count").read_text())
assert receipt['rung2']['session_steps']>=100000
receipt['rung2']['additional_commands'].append('rustc oracle/session.rs with generated bindings')
owner=Path("native-owner")
histories=int((owner/"owner.count").read_text())
ref=sum(ln.startswith(("origins ","sealed ")) for ln in Path("vectors").read_text().splitlines())
assert histories==ref and ref>=11
negative=(owner/"skipped").read_text().splitlines()
assert len(negative)==10
assert negative==(owner/"replaced").read_text().splitlines()
wasm_histories=int((owner/"wasm.count").read_text())
assert wasm_histories==histories
assert f'{histories}/{histories} passed' in (owner/"tests.log").read_text()
steps=int((owner/"churn.count").read_text())
assert steps>=100000
receipt["rung2"]["native_owner"]={"steps":steps,"histories":histories,"detected_skips":negative,"detected_replacements":negative,
                                  "wasm_histories":wasm_histories,"three_arm_histories":histories}
receipt["rung2"]["additional_commands"].append("oracle/native.sh using GcLiveSeal with --owner")
receipt["rung2"]["release_bake_requests"]=int(Path("bake-probe.count").read_text())
receipt["rung2"]["additional_commands"].append("python3 oracle/adapter/bake_probe.py")
checked=Path("wasm-core.log").is_file()
assert checked == (receipt["rung2"]["release_bake_requests"]==3)
receipt["rung2"]["release_core_typechecked"]=checked
if checked:
    receipt["rung2"]["release_game_scope_calls"]=int(Path("game.count").read_text())
    assert receipt["rung2"]["release_game_scope_calls"]==3
    receipt["rung2"]["additional_commands"].append("python3 oracle/adapter/game.py")
    receipt["rung2"]["additional_commands"].append(
        "cargo check --offline --locked --target wasm32-unknown-unknown --release -p exact-game-core --lib")

totals={}
for package in ['exact-game-core','exact-game-scene','scene-text']:
    log=Path(package+'.log').read_text()
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)
    assert counts and sum(int(a) for a,b in counts)>0
    totals[package]={'passed':sum(int(a) for a,b in counts),
                     'ignored':sum(int(b) for a,b in counts),'failed':0}
targeted=totals.pop("scene-text")
scene_tests=set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ok$",Path("scene-text.log").read_text(),re.M))
core=Path("exact-game-core.log").read_text()
calls={}
for line in Path("content.calls").read_text().splitlines():
    case, _, entry = line.rpartition(" ")
    calls.setdefault(case,[]).append(entry)
tests={}
trace={}
checkpoint="a_game_without_content_runs_no_setup_when_a_checkpoint_opens"
assert "gc_history_apply_next" in calls.get(checkpoint,[])
sealed_case="a_save_rebuilds_content_from_the_arguments_that_sealed_it"
assert all(entry in calls.get(sealed_case,[]) for entry in root_entries)
for entry in root_entries:
    log=Path(entry+'-skip.log').read_text()
    assert 'skipped '+entry in log and '... FAILED' in log
assert 'restore stopped before publication' in Path('open-skip.log').read_text()
for row in csv.DictReader((group/'coverage.csv').open()):
    path=row['rust_path']
    source=Path(os.environ['RUST_TREE'])/path
    assert source.read_bytes().count(b'\n')==int(row['rust_lines'])
    if row['kind']!='test':
        continue
    cases=re.findall(r'#\[test\]\s*(?:#\[[^\n]+\]\s*)*fn (\w+)\(',source.read_text())
    assert cases
    module=source.stem
    prefix="" if module=="content" else module+"::"
    qualified=[]
    for name in cases:
        found=re.findall(r'^test ('+prefix+r'(?:\w+::)*'+name+r')(?: - should panic)? \.\.\. ok$',core,re.M)
        assert len(found)==1, (name,found)
        qualified+=found
    tests[path]=len(cases)
    observed={name:[entry for entry in calls.get(name,[]) if
                    name==checkpoint or not entry.startswith("gc_history_")] for name in qualified}
    missed=[name for name in qualified if not observed[name]]
    trace[path]={"reached_k":len(cases)-len(missed),"no_observed_call":missed,
                 "first_call":{name:observed[name][0] for name in qualified if observed[name]}}
    if row["status"]=="replayed":
        assert not missed, missed
# Require both requests in the actual success and refusal tests. A
# stock Rust fallback can still trigger unrelated K calls in these tests.
bakes={}
for case in ["look_bake::finalized_assets_use_the_same_description_at_export_and_session_creation",
             "look_bake::seeded_asset_omitted_from_export_is_refused_at_session_creation"]:
    entries=calls.get(case,[])
    assert all(entry in entries for entry in bake_entries), (case,entries)
    assert entries.index(bake_entries[0])<entries.index(bake_entries[1]), case
    bakes[case]=bake_entries
baked="look_bake::two_games_with_the_same_type_and_key_draw_their_own_rows"
assert all(entry in calls[baked] for entry in [*bake_entries, "gc_content_baked_scope"])
bakes[baked]=[*bake_entries, "gc_content_baked_scope"]
# Neither primary suite submits development commands to the parser.
# Require actual dependent calls through the named Rust test threads.
witnesses={}
for name in ["gc_content_command_tool", "gc_content_extent_text", "gc_authoring_description_commands", "gc_authoring_description_check_command_extents",
             "gc_authoring_description_check_command_value", "gc_content_command_text", "gc_content_part_unpack"]:
    cases=sorted(case for case in scene_tests if name in calls.get(case,[]))
    assert cases, name
    witnesses[name]=cases
for entry in queue_entries:
    assert any(case.startswith("content_initialisers::") and entry in entries for case,entries in calls.items()),entry
assert {'gc_content_registered','gc_content_ordinary'}<=set(calls["main"])
registered,=[line.split() for line in Path('vectors').read_text().splitlines() if line.startswith("registered ")]
receipt["rung2"]["ordinary_registration"]={"name":bytes.fromhex(registered[1]).decode(),
    "shape":registered[2],"hz":int(registered[3]),"description_digest":registered[4]}
receipt["rung3"]={
    "bake_calls":bakes,
    "sealed_calls":{sealed_case:root_entries},
    "checkpoint":{"case":checkpoint, "provider":"gc_history_apply_next",
                  "negative_control":"oracle/adapter/checkpoint.sh"},
    "targeted_dependent":{"command":"cargo test --offline --locked -p exact-game-scene-text --lib --test development --test look_part -- --test-threads=2",
                          "results":targeted, "runtime_calls":witnesses},
    "command":"cargo test --offline --locked -p <package> -- --test-threads=2",
    "negative_control":"python3 oracle/adapter/skip.py", "detected_skips":skips,
    "adapter_entries":len(installed), "detected_replacements":replaced,
    "cargo_bindings":sorted({entry for case,entries in calls.items() if case!="main" for entry in entries}),
    "harness_bindings":sorted(set(calls.get("main",[]))),
    "packages":totals,"assigned_tests":tests,"runtime_trace":trace,
    "adapter_vector_rows":len(Path("vectors").read_text().splitlines()),
    "scope":"Runtime calls for the subsets documented in README.md. Other game core owners and generic callbacks remain Rust."}
runtime=receipt["rung3"]
assert set(installed)==set(runtime["cargo_bindings"]) | set(runtime["harness_bindings"])
assert runtime["adapter_entries"]==len(runtime["detected_replacements"])==len(runtime["detected_skips"])-1
receipt['sha256']={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in ('vectors','content.lsrk')}
receipt["laser_sha256"],receipt["lean_checker_sha256"]=Path("compiler-pair").read_text().splitlines()
assert receipt['compiler']==Path('compiler-pin').read_text().strip()
Path("evidence.json").write_text(json.dumps(receipt,indent=2)+'\n')
print(totals, {p:v['reached_k'] for p,v in trace.items()})

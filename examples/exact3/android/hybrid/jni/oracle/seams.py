"""The joined build installs the actual owners. Do not duplicate a provider's bank in JNI."""
from pathlib import Path
import re

root=Path(__file__).resolve().parents[2]
# These APIs serve provider adapters in the joined build.
# Also require the controllers that call the shared APIs internally.
providers={
    "appslot_api":"ah_app_begin ah_app_register ah_app_reply",
    "hook_api":"ah_window_hook_begin ah_window_hook_complete",
    "motion/layout_motion":"ah_layout_motion_observe",
    "motion/outputs":"ah_gesture_axis ah_gesture_action ah_gesture_lift ah_gesture_hint ah_gesture_offsets",
    "motion/gestures":"ah_gestures_sample_transform ah_android_transition",
    "drive_api":"ah_motion_begin ah_motion_complete",
    "binding_api":"ah_registration_start ah_registration_reply ah_registration_value",
    "commits_api":"ah_commit_keep ah_commit_view ah_commit_retire",
    "haptics_api":"ah_event_space ah_cue_post ah_cue_take",
    "frame_api":"ah_buffer_view",
    "error_api":"ah_message_view ah_message_write",
    "paragraph_api":"ah_measure_start ah_measure_continue",
    "pending_api":"ah_call_output ah_local_calls_take_local_calls",
    "arm_api":"ah_alarm_post ah_deadlines_next_deadline",
    "clock_api":"ah_clock_sample ah_clock_verdict",
    "packets_api":"ah_packet_read ah_packet_retire",
    "aborted_api":"ah_http_take_aborts",
}

# Require a failure of the same JNI fixture against the K motion engine.
layout_calls={"ah_android_transition","ah_layout_motion_observe","ah_jni_observe",
              "ah_jni_rectangle","ah_jni_sample","ah_handle_dispatch","ah_jni_select"}

def imports():
    listed=(root/"jni/join.txt").read_text().splitlines()
    result=set()
    for name in providers:
        if name.startswith("motion/"): continue
        path=root/"shared"/(name+".lsrk")
        assert "../shared/"+path.name in listed
        result.update(re.findall(r"@export_abi\npub fn (ah_\w+)\(",path.read_text()))
    for name in ("gestures","outputs","layout_motion"):
        module=root/"motion"/(name+".lsrk")
        assert "../motion/"+module.name in listed
        result.update(re.findall(r"@export_abi\npub fn (ah_\w+)\(",module.read_text()))
    return result


def instrument(work,entries,release):
    imports()
    table={}
    abi=work/"abi/switch.rs"
    code=abi.read_text()
    for name in providers:
        assert (name if "/" in name else "shared/"+name)+".lsrk" in release
    published=set(" ".join(providers.values()).split())
    for symbol in sorted(published|layout_calls):
        value,target,test=entries[symbol]
        at=code.index("{",code.index("pub fn "+symbol+"("))+1
        guard='if std::env::var("AH_SKIP").as_deref()==Ok("'+symbol+'"){return Ok('+value+');}'
        code=code[:at]+guard+code[at:]
        table[symbol]=(target,test if symbol in published else "ah_vm_layout")
    abi.write_text(code)
    return table


def exercise(work,pkg,cmd,env,controls,integration,c):
    import json
    records=c.run([*cmd,"--no-run","--message-format=json"],pkg,env=env)
    bins={a["target"]["name"]:a["executable"] for a in map(json.loads,records.splitlines())
          if a.get("executable") and a["profile"]["test"]}
    positives=(work/"package.log").read_text()
    refused={}
    for name,(target,test) in controls.items():
        log=work/("jni_skip_"+name+".log")
        cases=[bins[target],test]
        if name in layout_calls and test!="ah_vm_layout":
            cases.append("ah_vm_layout")
        integration.suite(pkg,cases,dict(env,AH_SKIP=name),log,True)
        failed=re.findall(r"^test (\S+) \.\.\. FAILED$",log.read_text(),re.M)
        assert failed and all("test "+case+" ... ok" in positives for case in failed),name
        if name in layout_calls:
            assert any(case.endswith("::ah_vm_layout") for case in failed),name
        refused[name]=failed
        print("Joined bypass refused",name,flush=True)
    return refused

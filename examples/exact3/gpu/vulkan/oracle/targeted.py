"""One explicit semantic mutation per additional production export."""
from pathlib import Path
import json,os,platform,re,subprocess,sys
import fault_run

faults = {
    "access_enter": ("let src=q[1] | q[4]", "let src=q[1]"),
    "access_lower": ("stages=stages | 4", "stages=stages | 8"),
    "access_ticks": ("delta=q[1]-%q[0]", "delta=q[0]-%q[1]"),
    "access_reserve": ("if size>q[5]", "if size>=q[5]"),
    "admission_compute": ("q[0]*q[1]>q[6]", "q[0]*q[1]>=q[6]"),
    "admission_binding": ("q[2]>limit", "q[2]>=limit"),
    "admission_footprint": ("row>q[3]/rows", "row>=q[3]/rows"),
    "admission_image": ("left-=rows*row", "left-=0"),
    "admission_index": ("q[0]==2", "q[0]==1"),
    "adapter_choose": ("rank<q[0]", "rank<=q[0]"),
    "adapter_version": ("q[1]>q[2]", "q[1]>=q[2]"),
    "adapter_slot": ("q[0]%3", "as_u64(as_u32(q[0]))%3"),
    "adapter_lost": ("or q[0]==2", "or q[0]==3"),
    "adapter_observe": ("and q[1]==0", "and q[1]==1"),
    "adapter_model": ("u&52", "u&48"),
    "objects_evict": ("q[i]<q[pick]", "q[i]<=q[pick]"),
    "objects_lazy": ("if fallback==32", "if fallback<=32"),
    "objects_feedback": ("var served=q.len>2", "var served=q.len>=2"),
    "objects_mip": ("if size==0: q[3+i]=1", "if size==0: q[3+i]=0"),
    "commands_classify": ("tail=as_u64(i)+1", "tail=as_u64(i)"),
    "commands_zero": ("q[1]=192", "q[1]=193"),
    "commands_viewport": ("f32_to_bits(-height)", "f32_to_bits(height)"),
    "windows_config": ("turn==1 or turn==3", "turn==1 or turn==2"),
    "windows_answer": ("q[2]=q[3]", "q[2]=0"),
    "clock_target": ("q[5]=p", "q[5]=0"),
    "clock_observe": ("target>q[5]", "target>=q[5]"),
    "clock_poll": ("if q[2]==0", "if q[2]!=0"),
    "clock_rearm": ("q[1]=q[1]+%1", "q[1]=q[1]+%2"),
    "present_queued": ("e==-1 or e==-2", "e==-1 or e==-3"),
    "present_acquire": ("q[4+i]<=q[0]", "q[4+i]<q[0]"),
    "present_extent": ("q[0]==0 or q[1]==0", "q[0]==0 and q[1]==0"),
    "queue_reap": ("if code!=1:", "if code==0:"),
    "queue_faults": ("q[i]>q[0]", "q[i]>=q[0]"),
    "queue_offscreen": ("q[2]>q[3]", "q[2]>=q[3]"),
    "processor_mean": ("q[j+1]<since", "q[j+1]<=since"),
    "processor_spread": ("let b=f64_from_bits(q[3+(n-1)/2])", "let b=a"),
    "readings_directory": ("q[2]&63", "q[2]&62"),
    "readings_spans": ("fraction)*1000.0", "fraction)*100.0"),
    "readings_thermal": ("q[0]<2", "q[0]<=2"),
}

def main():
    root = Path.cwd()
    findings = {}
    records = {}
    updated = {}
    staged = sys.argv[1:] == ["--staged"]
    # group.py also serves as a standalone CLI and validates argv on import.
    args = sys.argv
    try:
        sys.argv = [args[0], "test"]
        import group as g
    finally:
        sys.argv = args
    for script in sorted(root.glob("*/oracle/stage.py")):
        directory = script.parent.parent
        name = directory.name
        folder = fault_run.TARGET / ("vulkan_" + name)
        prefix = (root/"vendor/device/types.lsrk").read_text()+"\n" if name=="admission" else ""
        source = (directory/(name+".lsrk")).read_text()
        entries = re.findall(r"@export_abi\npub fn (gv_\w+)", source)
        edits = {e[3:]: faults[e[3:]] for e in entries}
        # The combined run has just rendered the per-file vectors. An
        # isolated invocation must also work without an earlier full build.
        if not staged or name in ("access", "admission"):
            os.chdir(directory)
            g.group = name
            g.S = folder = fault_run.TARGET/"vulkan_targeted"/name
            folder.mkdir(exist_ok=True,parents=True)
            (folder/"unit.lsrk").write_text(prefix+source)
            (folder/"prefix").write_text(prefix)
            g.replay(entries)
            os.chdir(root)
        files = fault_run.original(name, name, folder)
        assert files["prefix"] == prefix.encode()
        record = fault_run.explicit(name+"/"+name, files, edits)
        assert record["results"].keys()==edits.keys()
        if "files" in record:
            updated[name] = record
        records[name] = dict(compiler=record["compiler"], files=fault_run.inputs(files),
                             edits=record["edits"])
        for key,(old,new) in edits.items():
            row = record["results"][key]
            assert row["exit"]==1 and row["failed"]>0
            findings[key] = dict(was=old, became=new, **row)
    assert findings.keys()==faults.keys()
    data=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),
              rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
              inputs=records,explicit_records=updated,refused=findings)
    Path("targeted-evidence.json").write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    main()

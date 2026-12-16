"""Assemble the same K library for the build-only and integrated checks."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

from groups import inputs
from schemas import separate, siblings

entries = [
    "velocity", "word", "easing", "math", "spring", "uikit", "property", "color_css",
    "color", "path", "transition", "parse", "animation", "animation_schedule",
    "animation_parse", "engine_slots", "engine_links", "engine", "engine_first_frame",
    "engine_schedule", "engine_clock", "engine_animate", "engine_timeline", "engine_path",
    "engine_played", "engine_hold", "gesture_mod", "gesture_types", "gesture_commit",
    "gesture_program", "gesture_dsl", "gesture_script", "gesture_arena_mod",
    "gesture_arena_step", "gesture_reorder_helpers", "gesture_reorder_a11y",
    "gesture_reorder_mod", "gesture_runtime",
]
libm = [file.with_suffix("").as_posix() for file in sorted(Path("vendor/base/libm").glob("*.lsrk"))]
color = ["vendor/color/"+Path(f).stem for f in Path("vendor/color/join").read_text().split()]
num = ["vendor/num/"+f for f in ("records","decimal","writer","lib","digits","text","utf8")]


def source(files):
    paths=inputs()
    return "\n".join(paths[f].read_text() for f in files)+"\n"


def prepare(directory, report):
    files=list(inputs())
    shared=["types","timeline_rows","clock_rows","wasm_runtime","engine_index"]
    if files!=["vendor/base/text"]+libm+num+color+shared+entries:
        raise ValueError("join must include every motion input once in dependency order")
    joined=source(files)
    body,imports=separate(joined,directory)
    src=directory/"motion.lsrk"
    src.write_text(body)
    modules=[src,directory/"schema.lsrk",*(directory/path.name for path in siblings())]
    report.update(joined_files=len(files),sha256=hashlib.sha256(joined.encode()).hexdigest(),
                  schema_imports=imports,
                  module_sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in modules})
    return body,files


def compile_target(directory, target, modules):
    args=[os.environ["LASER"],"build","motion.lsrk","--target="+target,"--release","--lean","--json"]
    if target=="native64":
        name,magic="libmotion.a",b"!<arch>\n"
        args.extend(["--static-lib",name])
    else:
        name,magic="motion.wasm",b"\0asm"
        args.extend(["--wasm-ld-arg","-zstack-size=1048576","-o",name])
    run=subprocess.run(args,cwd=directory,stdout=subprocess.PIPE,text=True)
    if run.returncode:
        raise SystemExit(f"{target} build exited {run.returncode}\n{run.stdout}")
    result=json.loads(run.stdout)
    if not result["ok"] or result["verification_mode"]!="lean4":
        raise SystemExit(f"{target} build did not pass Lean verification: {result}")
    if target=="native64" and (result["omitted"] or result["modules"]!=modules):
        raise SystemExit(f"incomplete native build: {result}")
    artifact=directory/name
    size=artifact.stat().st_size
    with artifact.open("rb") as f:
        if size<=len(magic) or f.read(len(magic))!=magic:
            raise SystemExit(f"invalid {name}")
    if target=="wasm32" and (result["target"]!=target or result["wasm_bytes"]!=size):
        raise SystemExit(f"incomplete wasm32 build: {result}")
    return dict(bytes=size,verification=result["verification_mode"],
                approved=result["lean_approved"],total=result["lean_total"])


def build():
    root=os.environ.get("CARGO_TARGET_DIR") or None
    if root:
        Path(root).mkdir(parents=True,exist_ok=True)
    # Never accept stale outputs, overwrite test evidence or use a Rust workspace.
    with tempfile.TemporaryDirectory(prefix="motion-build-",dir=root) as tmp:
        directory=Path(tmp)
        report={}
        prepare(directory,report)
        for target in ("native64","wasm32"):
            report[target]=compile_target(directory,target,len(report["module_sha256"]))
        print(json.dumps(dict(ok=True,**report),sort_keys=True))


if __name__=="__main__":
    build()

"""Use the original hostless dependent test with a native scratch library."""
from pathlib import Path
import shutil, os, json, platform
import group as g
from adapter import overlay

def run():
    folder=g.S.parent/"trial"/"dependent"
    folder.mkdir(parents=True,exist_ok=True)
    for d in ("game","gpu","android/shell"):
        dst=folder/d
        if dst.exists():shutil.rmtree(dst)
        shutil.copytree(g.rust/d,dst,ignore=shutil.ignore_patterns(".git","target"))
    for d in ("apple","web","guide"):
        if (g.rust/d).exists() and not (folder/d).exists():
            (folder/d).symlink_to(g.rust/d,target_is_directory=True)
    crate=overlay.host(folder/"gpu")
    overlay.adapt(crate)
    p=crate/"src/lib.rs"
    p.write_text(p.read_text().replace("#[cfg(test)]\n#[allow(unsafe_code)]\nmod clock_bridge;","#[allow(unsafe_code)]\nmod clock_bridge;"))
    p=crate/"src/pacing.rs"
    s=p.read_text().replace('#[cfg(any(target_os = "android", test))]','')
    p.write_text(s.replace("#[cfg(test)]\n    display_unparks:","display_unparks:"))
    p=folder/"game/android/Cargo.toml"
    if platform.system()=="Darwin":
        s=p.read_text()
        dep=next(line for line in s.splitlines() if line.startswith("exact-gpu-vulkan ="))
        p.write_text(s.replace(dep,"").replace("[dependencies]","[dependencies]\n"+dep))
    cmd=["cargo","build","--offline","--locked","--manifest-path",folder/"game/Cargo.toml","--message-format=json","-p","exact-game-android"]
    raw=g.run(cmd,"host")
    return execute(folder,raw)

def execute(folder,raw):
    libs={}
    dirs=set()
    for item in map(json.loads,raw.splitlines()):
        if item.get("reason")!="compiler-artifact":continue
        for file in item["filenames"]:
            if file.endswith((".so",".dylib",".dll")): dirs.add(Path(file).parent)
            if file.endswith(".rlib"):
                libs[item["target"]["name"]]=file
                dirs.add(Path(file).parent)
    test=g.rust/"game/android/tests/vulkan_executor.rs"
    exe=folder/"vulkan-wake"
    args=["rustc","--test","--edition=2024",test,"-o",exe,"-L",f"native={g.S}"]
    if platform.system()=="Darwin":
        args+=["-Aexplicit_builtin_cfgs_in_flags","--cfg",'target_os="linux"']
    for d in sorted(dirs): args+=["-L",f"dependency={d}"]
    for n in ["exact_android_shell","exact_game_android","exact_game_host","exact_game_mount","exact_gpu_device","exact_gpu_vulkan"]:
        args+=["--extern",n+"="+libs[n]]
    g.run(args,"host-test")
    log=g.run([exe,"--test-threads=1"],"host-wake")
    passed=sum(line.startswith("test ") and line.endswith(" ... ok") for line in log.splitlines())
    assert passed and "0 failed" in log
    return dict(package="exact-game-android",test="vulkan_executor",passed=passed,hostless=True)

"""Preserve every failed target and ignore count. A host failure cannot earn rung 3."""
import hashlib,os,platform,re,subprocess
from pathlib import Path
from .install import install

def qualify(S,rust):
    # The pinned crate has a crate-wide cfg excluding macOS. Its stock
    # test binaries there contain no access code, even with surface-tests.
    if platform.system()=="Darwin":
        cfg='#![cfg(any(target_os = "linux", target_os = "android", target_os = "windows"))]'
        assert cfg in (rust/"gpu/vulkan/src/lib.rs").read_text()
        return dict(passed=False,commands=[],skipped=["stock","overlay","dependent","frames",
                    "indirect","surface","traces","seeded_traces"],reason="gpu/vulkan/src/lib.rs excludes macOS")
    tree=install(rust,S)
    env={**os.environ,"GV_ACCESS_LIB":str(S)}
    tests={}
    for folder in ("gpu/vulkan/tests","game/tools/gpu-census/tests"):
        for p in (rust/folder).rglob("*.rs"):
            rel=p.relative_to(rust)
            assert p.read_bytes()==(tree/rel).read_bytes()
            tests[str(rel)]=hashlib.sha256(p.read_bytes()).hexdigest()
    results=[]
    def case(name,root,package,*extra):
        cmd=["cargo","test","--manifest-path",str(root/"Cargo.toml"),"--offline","--locked",
             "--no-fail-fast","-p",package,*extra]
        print("access",name,flush=True)
        result=subprocess.run(cmd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        output=result.stdout
        (S/(name+".log")).write_text(output)
        def clean(line):
            return line.replace(str(S.resolve()),"$S").replace(str(S),"$S").replace(str(rust),"$RUST_TREE")
        counts=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",output)
        passed,failed,ignored=[sum(int(r[i]) for r in counts) for i in range(3)]
        errors=[clean(line) for line in output.splitlines() if re.search(
            r" \.\.\. FAILED$|Vulkan loader lists no|ERROR_LAYER_NOT_PRESENT|ERROR_INCOMPATIBLE_DRIVER|provide the pinned validator|^error|No suitable|AdapterNotFound|no compatible|No available|[Nn]o adapter|NoAdapter|No GPU|No suitable|[Nn]o Vulkan|^requested|wgpu adapter",line)]
        errors=list(dict.fromkeys(errors))
        linked=None
        if name in ("stock","overlay","frames","surface"):
            binary=re.search(r"Running (?:unittests src/lib|tests/frames)\.rs \((.+)\)",output)
            if binary:
                symbols=subprocess.check_output(["nm","-g",binary[1]],text=True)
                linked=sorted(set(re.findall(r"laser_(gv_\w+)",symbols)))
        if result.returncode:
            print(clean(output[-1200:]),flush=True)
            if not errors:errors=[clean(output[-700:])]
        exercised=[m for m in re.findall(r"^test ((?:hazards|timestamps)::.*?) \.\.\. ok$",output,re.M)]
        results.append(dict(name=name,command=clean(" ".join(cmd)),exit=result.returncode,passed=passed,failed=failed,
                            ignored=ignored,errors=errors,access_tests=sorted(exercised),linked=linked))
    case("stock",rust/"gpu","exact-gpu-vulkan")
    case("overlay",tree/"gpu","exact-gpu-vulkan")
    case("dependent",tree/"game","exact-gpu-census")
    case("frames",tree/"game","exact-gpu-census","--test","frames","--","--ignored","--exact","game_frames_on_both_executors")
    case("indirect",tree/"gpu","exact-gpu-vulkan","--features","corpus","--lib","--","--ignored","indirect_arguments_match_the_equivalent_direct_draw")
    case("surface",tree/"gpu","exact-gpu-vulkan","--features","surface-tests","--lib")
    surface=results.pop()
    case("traces",tree/"gpu","exact-gpu-vulkan","--features","surface-tests","--lib","--","--ignored","--exact","surfaces::validated_surface_barrier_traces")
    traces=results.pop()
    case("seeded_traces",tree/"gpu","exact-gpu-vulkan","--features","surface-tests","--lib","--","--ignored","--exact","surfaces::validated_seeded_surface_barrier_traces")
    seeded=results.pop()
    return dict(traces=traces,seeded_traces=seeded,surface=surface,test_sources=len(tests),sha256=hashlib.sha256(str(sorted(tests.items())).encode()).hexdigest(),
                passed=all(t["exit"]==0 and t["passed"]==1 for t in (traces,seeded)) and surface["exit"]==0 and surface["passed"]>0 and all(r["exit"]==0 and r["passed"]>0 for r in results) and len(results[1]["access_tests"])>=6,commands=results)

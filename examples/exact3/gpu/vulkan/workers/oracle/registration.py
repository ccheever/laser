"""Cross overflow checking and debug assertions on the same captured launch inputs."""
from pathlib import Path
import re
import sys


def compare(s, run, bridge, crate, dependencies):
    source = Path("oracle/launch_harvest.rs").read_text()
    result = []
    for side in ("stock", "overlay"):
        if side == "overlay":
            source = source.replace("src/resources/warm.rs", "src/worker_warm.rs")
        path = crate/"tests"/("width_"+side+".rs")
        path.write_text("use ash::vk; use std::io::Write;\n"+source+Path("oracle/registration.rs").read_text())
        for checks, debug in [("yes","no"), ("no","yes"), ("yes","yes"), ("no","no")]:
            label = f"width-{checks}-{debug}"
            target = s/(label+"-"+side)
            args = ["rustc","--edition=2024","--test",path,"-O","-Coverflow-checks="+checks,
                    "-Cdebug-assertions="+debug,"--extern",f"worker_bridge={bridge}",*dependencies,"-o",target]
            run(args,target.name+"-build.log")
            out = run([target,"--exact","registration_limits","--nocapture"],target.name+".log")
            lines = re.findall(r"REG .*",out)
            n = int(re.search(r"registrations (\d+)",out)[1])
            assert len(lines)==n and n>0 and "1 passed" in out
            caught = sum("Some(" in line for line in lines)
            assert bool(caught)==(checks=="yes")
            if side=="stock":
                result.append(dict(overflow=checks,debug=debug,compared=n,panics=caught,rows=lines))
            else:
                gold=next(r for r in result if (r["overflow"],r["debug"])==(checks,debug))
                expected=gold.pop("rows")
                assert len(expected)==n
                for a,b in zip(expected,lines):
                    assert a==b,(label,a,b)
    return result


def libraries(s, log):
    import json
    libs = {}
    paths = set()
    for line in log.splitlines():
        if not line.startswith("{"):
            continue
        entry = json.loads(line)
        for file in entry.get("filenames",[]):
            if file.endswith(".rlib"):
                paths.add(Path(file).parent)
                name=entry["target"]["name"]
                if name in ("ash","exact_gpu_device","exact_gpu_manifest","rustix"):
                    libs[name]=file
    required={"ash","exact_gpu_device","exact_gpu_manifest"}
    # Only the Linux/Android CPU sampler calls rustix.
    if sys.platform in ("linux","android"):
        required.add("rustix")
    assert required<=libs.keys(), required-libs.keys()
    response=s/"width-libs"
    response.write_text("".join(f"-Ldependency={p}\n" for p in sorted(paths))+
                        "".join(f"--extern\n{k}={v}\n" for k,v in sorted(libs.items())))
    return ["@"+str(response)]

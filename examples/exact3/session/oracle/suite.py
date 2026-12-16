"""Call each published replay function against the same compiled session."""
import hashlib
import json
from replay_result import complete
import os
import re
from pathlib import Path
import runpy
import shlex
import shutil
import subprocess
import tempfile
from combined import assemble, namespaced


def transport_calls():
    # Keep every observed line, including repeated calls and send failures.
    api=runpy.run_path("oracle/render.py")
    tests=[api["replay"]()]
    for i,raw in enumerate(Path("oracle/calls.jsonl").read_text().splitlines()):
        _,sent,op,kind,*info=json.loads(raw)
        if kind=="send_error":
            body=f"ses_transport_failed_send(op: {op},sent: {sent})"
        else:
            actual,text,answer,err=info if info else (0,"",None,None)
            status=2 if kind=="closed" else 1 if err is not None else 0 if sent==actual else 3
            if answer is None:
                answer=255 if err is not None else 256
            named=api["lit"](text.encode())
            expected=api["lit"]((text if status<2 else "").encode())
            body=(f'ses_transport_line(op: {op},answer: {answer},sent: {sent},actual: {actual},'
                  f'old: b"",named: {named},expected: {expected},status: {status},action: 99)')
        tests.append(f"pub fn test_ses_transport_capture_{i}() -> bool:\n\treturn {body}\n")
    assert len(tests)>1
    return "\n".join(tests)


def replay_source(dest):
    source=(dest/"session.lsrk").read_text()
    # Keep the published imports for the library. Only the test module
    # needs a large stack, incompatible with a cross-file arena borrow.
    rows=source.splitlines(keepends=True)
    imports=[line for line in rows if line.startswith("from ")]
    for i,line in enumerate(imports):
        if line.startswith('from "engine_registry.lsrk"'):
            header,names=line.rstrip().split(" import ",1)
            extra=("ses_engine_registry","ses_engine_make","ses_engine_made","ses_engine_lend",
                   "ses_engine_compare","ses_engine_dropped","ses_engine_post","ses_engine_posted","ses_engine_consumed")
            unique=dict.fromkeys([*names.split(", "),*extra])
            imports[i]=header+" import "+", ".join(unique)+"\n"
    providers=[]
    staged=set()
    for name in ("abandoned","calls","visit","targets","compiled","slots","candidate","selected","source_files","hits","work"):
        header=f'from "{name}.lsrk" import '
        if not any(line.startswith(header) for line in imports):
            continue
        imports=[line for line in imports if not line.startswith(header)]
        lines=(dest/f"{name}.lsrk").read_text().splitlines(keepends=True)
        for line in lines:
            if line.startswith("from "):
                assert line.split('"')[1] in staged or line in imports or (
                    line.startswith('from "types.lsrk" import ') and any(line.split()[-1] in row.split(" import ")[1].strip().split(", ") for row in imports if row.startswith('from "types.lsrk"'))
                ),line
            else:
                providers.append(line.removeprefix("pub ") if line.startswith("pub fn ses_") else line)
        staged.add(name+".lsrk")
    return "".join(imports+providers+[line for line in rows if not line.startswith("from ")])


def qualify_replay(dest,program):
    """The test driver links every object, including private helpers.

    Keep the library sources and imports intact. Give each repeated
    function in the replay root a distinct native name, with the same
    spelling at its local calls. Ignore byte strings and comments.
    """
    visited=set()
    functions=set()
    def visit(text):
        for name in re.findall(r'^from "([^"]+)" import ',text,re.M):
            if name in visited:
                continue
            visited.add(name)
            child=(dest/name).read_text()
            functions.update(re.findall(r"^(?:pub )?fn (\w+)\(",child,re.M))
            visit(child)
    visit(program)
    local=set(re.findall(r"^(?:pub )?fn (\w+)\(",program,re.M))
    aliases={key:"ses_replay_"+key for key in functions & local}
    if not aliases:
        return program
    assert not set(aliases.values()) & (functions | local)
    assert not any(name.startswith("test_") for name in aliases)
    pattern=r'(?m)b?"(?:\\.|[^"\\])*"|//[^\n]*|\b[A-Za-z_]\w*'
    return re.sub(pattern,lambda m:aliases.get(m[0],m[0]),program)


def cases(group):
    root=Path.cwd()
    env=os.environ.copy()
    try:
        if group=="inspect" and not Path(group,"oracle/vectors.jsonl").exists():
            # The first inspection merge includes the Rust harvest but
            # omits its output. Use this lane's capture in scratch.
            with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
                renderer=Path(stage,"oracle")
                renderer.mkdir()
                for file in ("positions.json","render.py"):
                    shutil.copyfile(Path(group,"oracle",file),renderer/file)
                shutil.copyfile("oracle/runs/inspect-vectors.jsonl",renderer/"vectors.jsonl")
                os.chdir(stage)
                try:
                    return runpy.run_path("oracle/render.py")["replay"]()
                finally:
                    os.chdir(root)
        os.chdir(group)
        if group in ("checks","sources","carriers","jobs","editing","selection","history","resident",
                     "host_edits","hosting","origin","launch","driver","inspect","commands"):
            tests=runpy.run_path("oracle/render.py")["replay"]()
            if group=="commands" and (root/"cli/sources.order").exists():
                os.chdir(root/"cli")
                tests+="\n"+namespaced("cli",runpy.run_path("oracle/render.py")["replay"]())
            if group=="resident":
                tests+="\n"+Path("../oracle/registry_replay.lsrk").read_text()
            if group=="history":
                tests+="\n"+Path("oracle/links.lsrk").read_text()+"""
pub fn test_ses_history_joined_archive() -> bool:
	var memory: FixedArray[u64,16970]=fixed_new()
	return ses_history_joined_archive(edit memory: memory.as_mut_slice())
"""
            return namespaced(group,tests)
        if group=="transport":
            return transport_calls()
        if group=="archive":
            return "\n".join(Path("oracle",p+".lsrk").read_text() for p in ("trace","vectors","private","pool","bulk"))
        if group=="waits":
            render=runpy.run_path("oracle/check.py")["replay"]
            waiting=runpy.run_path("oracle/replay.py")["suite"]
            return "\n".join([*render(Path("oracle/revisions.tsv").read_text().splitlines()),
                *waiting(),Path("oracle/edges.lsrk").read_text()])
        raise ValueError(f"{group} has no joined vector renderer")
    finally:
        os.chdir(root)
        os.environ.clear()
        os.environ.update(env)


def replay(groups,full,incremental=False):
    report=dict(compiler_pin=os.environ["K_PIN"],cases={},commands=[])
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    laser=os.environ["LASER"]
    with tempfile.TemporaryDirectory(prefix="ses_suite_",dir=target) as scratch:
        dest=Path(scratch)
        def run(*cmd):
            report["commands"].append(shlex.join(cmd).replace(laser,"$LASER"))
            try:
                return subprocess.check_output(cmd,cwd=dest,text=True,env={**os.environ,"TMPDIR":scratch})
            except subprocess.CalledProcessError as error:
                # The compiler returns failed cases on stdout even on a nonzero exit.
                try:
                    details=json.loads(error.output)
                    for entry in details.get("entries",[]):
                        if entry.get("error"):
                            print("Joined replay entry",entry.get("path"),entry["error"][-2000:],flush=True)
                    print("Joined replay failures",details.get("failures",[])[:10],
                          details.get("entry_errors",[]),flush=True)
                except (ValueError,AttributeError):
                    print(error.output[-4000:],flush=True)
                raise
        assemble(groups,dest,report)
        # Large archive replay frames need a custom stack. Borrowed
        # arena consumers must use the default linker on this compiler.
        # Run both graphs, without changing either set of test bodies.
        subprocess.run(["./shared/check.sh",*([] if full else ["replay"])],check=True)
        shared=runpy.run_path("shared/check.py")["tests"](Path("shared"))
        report["cases"]["shared"]=shared.count("pub fn test_")
        if full:
            contract=json.loads(Path("shared/evidence.json").read_text())
            assert contract["compiler_pin"]==report["compiler_pin"]
            assert contract["passed"]==contract["wasm"]==report["cases"]["shared"]>0
            report["shared"]=hashlib.sha256(Path("shared/evidence.json").read_bytes()).hexdigest()
        suite=dest/"suite.lsrk"
        with suite.open("w") as out:
            out.write(replay_source(dest))
            for name in groups:
                tests=cases(name)
                report["cases"][name]=tests.count("pub fn test_")
                assert report["cases"][name]>0,name
                out.write("\n"+tests+"\n")
        suite.write_text(qualify_replay(dest,suite.read_text()))
        print("Joined replay",report["cases"],flush=True)
        report["replay_sha256"]=hashlib.sha256(suite.read_bytes()).hexdigest()
        previous=Path("suite.json")
        if incremental:
            from index import validated_suite
            build=json.loads(Path("joined.json").read_text())
            old=json.loads(previous.read_text())
            validated_suite(build,old)
            for key in ("compiler_pin","sha256","inputs","modules","replay_sha256"):
                if old[key]!=report[key]:
                    raise ValueError(f"{key} changed, run joined and k-only")
            if list(old["cases"].items())[1:]!=list(report["cases"].items())[1:]:
                raise ValueError("group tests changed")
            print("Reusing identical joined library and group replay",old["replay_sha256"])
            for key in ("commands","group_passed","arms","group_wasm"):
                report[key]=old[key]
        else:
            result=complete(json.loads(run(laser,"test",suite.name,"--pilot-fuel","300000000","--json")),"suite.lsrk")
            assert result["ok"] and not result["fuel_exhausted"]
            assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
            report.update(group_passed=result["passed"],arms=result["arms"])
            if full:
                shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
                run(laser,"build",suite.name,"--lean","--release","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
                report["group_wasm"]=int(run("node","wasm.js","suite.wasm"))
        report["passed"]=report["group_passed"]+report["cases"]["shared"]
        assert report["passed"]==sum(report["cases"].values())
        print("Passed",report["passed"],report["arms"],flush=True)
        if full:
            assert set(contract["arms"])==set(report["arms"])
            report["wasm"]=report["group_wasm"]+contract["wasm"]
            assert report["wasm"]==report["passed"]
            print("Passed",report["wasm"],"wasm32",flush=True)
            previous.write_text(json.dumps(report,indent=2)+"\n")
        return report

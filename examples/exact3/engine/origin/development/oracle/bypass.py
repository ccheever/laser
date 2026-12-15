"""Negative controls run only in a second, disposable build of the oracle."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from integrate import instrument


# Each variant has the same arguments and ABI as the original entry.
# Clone internal callees as well, so e.g. a failed comparison actually
# reaches the edited trace transition.
faults = {
    "L1_equal": ("eod_compare", "running.eq_at(0, again)", "true"),
    "L2_changed": ("eod_compare_next eod_trace_next", "if not ok: return EOD_CHANGED",
                   "if not ok: return EOD_REFUSED"),
    "L3_short": ("eod_text eod_copy", "return text.len", "return text.len-1"),
    "L4_accounts": ("eod_open_next", "if accounts: return EOD_ACCOUNTS",
                    "if not accounts: return EOD_ACCOUNTS"),
    "L5_paging": ("eo_for_admitted_plan", "links=links|16", "links=links|0"),
    "L6_mapped": ("eo_for_admitted_plan", "links=links|64", "links=links|0"),
    "L7_font": ("eod_viewport", "view.font", "view.height"),
    "width": ("eod_viewport", "view.width", "view.font"),
    "height": ("eod_viewport", "view.height", "view.width"),
    "message": ("eod_text", "restart the session", "restart a session"),
    "select": ("eo_select", "return true", "return false"),
    "constructor": ("eod_open_next", "request<=EOD_TEST_ACCOUNTS: return EOD_DONE",
                    "request<=EOD_TEST_ACCOUNTS: return EOD_REFUSED"),
    "compile": ("eod_trace_next", "return EOD_RUNNING", "return EOD_REFUSED"),
}


def probe_source(source):
    parts = [source]
    for name, (chain, old, new) in faults.items():
        functions = chain.split()
        bodies = []
        for function in reversed(functions):
            body = re.search(r"^(?:@export_abi\n)?(?:pub )?fn " + function +
                             r"\([^\n]+(?:\n\t[^\n]+)+", source, re.M)[0]
            bodies.append(body)
        part = "\n\n".join(bodies)
        assert part.count(old) == 1, name
        part = part.replace(old, new)
        for function in functions:
            part = part.replace(function + "(", name.lower() + "_" + function + "(")
        parts.append(part)
    return "\n\n".join(parts) + "\n"


def dispatch(bindings):
    code = instrument(bindings)
    for name, (chain, _, _) in faults.items():
        function = chain.split()[0]
        header = re.search(r"^pub fn " + function + r"\((.*?)\).*?\{", code, re.M)
        args = ", ".join(p.split(":")[0] for p in header[1].split(", "))
        hook = f'''
    if std::env::var("EOD_FAULT").as_deref() == Ok("{name}") {{
        return {name.lower()}_{function}({args});
    }}'''
        code = code.replace(header[0], header[0] + hook)
    return code


entries = {
    "eod_compiled": "EOD_ADMIT_OPEN",
    "eod_compiled_selected": "EOD_DIRECTORY",
    "eod_compiled_with_application": "if authored { EOD_TEST_DIRECTORY } else { EOD_DIRECTORY }",
    "eod_style_trace": "EOD_READ",
    "eod_application_style_trace": "EOD_READ",
}


def bypasses(lib, compare):
    def choice(name, call, alternate):
        assert lib.count(call) + compare.count(call) == 1, name
        return f'if bypass("{name}") {{ {alternate} }} else {{ {call} }}'

    for name, answer in entries.items():
        arg = "authored" if name == "eod_compiled_with_application" else ""
        call = f"k::{name}({arg}).unwrap()"
        lib = lib.replace(call, choice(name, call, answer))
    for name, call, alternate in [
        ("a1", "compare(&plan.encode(), &again.take().unwrap().encode())",
         "if plan.encode() == again.take().unwrap().encode() { EOD_TABLE } else { EOD_CHANGED }"),
        ("a3", "Err(text(tag))", '''Err("the app's source changed since launch; restart the session".into())'''),
        ("a4", "k::eod_open_next(ctor, result.is_ok(), false).unwrap()",
         "if result.is_ok() { EOD_DONE } else { EOD_REFUSED }"),
        ("a5", "k::eod_inner(tag).unwrap()", "if tag == EOD_OPEN { EOD_MAP } else { EOD_TEST_MAP }"),
        ("a6", "k::eod_viewport(&mut words).unwrap()",
         "words = [1136852992, 1146290176, 1099431936]; true"),
        ("a8", "step(tag, true)", "EOD_COMPILE"),
    ]:
        lib = lib.replace(call, choice(name, call, alternate))
    lib = lib.replace("let plan = admitted.as_ref().unwrap();", '''
                if bypass("a7") {
                    tag = next(true);
                    let plan = admitted.take().unwrap();
                    let result = CollectionLinks::for_admitted_plan(&plan).select(plan);
                    tag = k::eod_open_next(tag, result.is_ok(), false).unwrap();
                    selection = Some(complete(tag, result)?);
                    continue;
                }
                let plan = admitted.as_ref().unwrap();''')
    lib += '''
fn bypass(name: &str) -> bool {
    std::env::var("EOD_BYPASS").as_deref() == Ok(name)
}
'''
    call = "k::eod_compare(a, b).unwrap()"
    compare = compare.replace(call, choice("a2", call, f"let _ = {call}; a == b"))
    return lib, compare


def controls(work, tree, run, cargo, source, data, oracle):
    trace = (oracle / "calls.tsv").read_text()
    src = tree / "engine/origin/development/src"
    files = [src / "lib.rs", src / "compare.rs", work / "development.rs", work / "libeod.a"]
    saved = [p.read_bytes() for p in files]
    results = {}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        target = Path(tmp)
        (target / "probe.lsrk").write_text(probe_source(source))
        cmd = ["build", "probe.lsrk", "--target=native64", "--lean", "--release",
               "--emit-abi", ".", "--static-lib", "libeod.a"]
        run(os.environ["LASER"], *cmd, cwd=target)
        code = dispatch((target / "probe.rs").read_text())
        lib, compare = bypasses(saved[0].decode(), saved[1].decode())
        path = target / "trace"
        def trial(bypass="", fault=""):
            path.write_text("")
            os.environ.update(EOD_BYPASS=bypass, EOD_FAULT=fault, EOD_TRACE=str(path))
            status, log = run(*cargo, "--quiet", cwd=tree, capture_status=True)
            if status:
                assert status == 101 and "panicked at" in log and "could not compile" not in log, log[-1500:]
                return "panic", path.read_text()
            return ("matched" if log == data else "changed"), path.read_text()

        try:
            files[2].write_text(code)
            shutil.copyfile(target / "libeod.a", files[3])
            assert trial() == ("matched", trace)
            # These runs use the same adapter as the real oracle.
            for name in faults:
                outcome, _ = trial(fault=name)
                assert outcome != "matched", f"K answer was ignored: {name}"
                results[name] = outcome
                print("linked", name, outcome, flush=True)
            files[0].write_text(lib)
            files[1].write_text(compare)
            assert trial() == ("matched", trace)
            refused = []
            for name in [*entries, *(f"a{i}" for i in range(1, 9))]:
                outcome, seen = trial(bypass=name)
                assert outcome == "matched", name
                if name == "a2":
                    assert seen == trace
                    assert trial(bypass=name, fault="L1_equal")[0] == "matched"
                else:
                    assert seen != trace, name
                refused.append(name)
                print("detected adapter bypass", name, flush=True)
        finally:
            for p, contents in zip(files, saved):
                p.write_bytes(contents)
            for key in ("EOD_BYPASS", "EOD_FAULT", "EOD_TRACE"):
                os.environ.pop(key, None)
        assert run(*cargo, cwd=tree) == data
        return dict(command="laser " + " ".join(cmd), oracle=" ".join(cargo + ["--quiet"]),
                    probe_sha256=hashlib.sha256((target / "libeod.a").read_bytes()).hexdigest(),
                    linked_faults=results, adapter_bypasses_refused=refused)

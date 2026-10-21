"""Sequential installed-rustc checks. Generated binaries are never committed."""

import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile
import time

# @ref LLP 0006.039#candidate-mechanisms-and-their-actual-guarantees — separate domain checks from behavioral intent


def rows():
    bare = "fn transfer(from:u32,to:u32)->u32 { from*100+to }\n"
    labels = "struct Transfer { from:u32,to:u32 }\nfn transfer(t:Transfer)->u32 { t.from*100+t.to }\n"
    nominal = "struct UserId(u32); struct InvoiceId(u32);\nfn lookup(user:UserId,invoice:InvoiceId)->u32 { user.0*100+invoice.0 }\n"
    units = "struct Milliseconds(u64); struct Seconds(u32);\nfn send(t:Seconds)->u32 {t.0}\n"
    checked = units + "fn convert(ms:Milliseconds)->Option<Seconds> { if ms.0%1000 != 0 {return None;} u32::try_from(ms.0/1000).ok().map(Seconds) }\n"
    return [
        {"id": "bare-valid", "source": bare + 'fn main(){println!("{}",transfer(4,9));}', "valid": True, "compiles": True, "oracle": "409"},
        {"id": "bare-unusual-valid", "source": bare + 'fn main(){println!("{}",transfer(9,4));}', "valid": True, "compiles": True, "oracle": "904"},
        {"id": "bare-swapped-invalid", "source": bare + 'fn main(){println!("{}",transfer(9,4));}', "valid": False, "compiles": True, "oracle": "409"},
        {"id": "alias-cross-domain-invalid", "source": 'type UserId=u32; type InvoiceId=u32; fn lookup(u:UserId,i:InvoiceId)->u32{u*100+i} fn main(){let u:UserId=4;let i:InvoiceId=9;println!("{}",lookup(i,u));}', "valid": False, "compiles": True, "oracle": "409"},
        {"id": "labels-valid", "source": labels + 'fn main(){println!("{}",transfer(Transfer{from:4,to:9}));}', "valid": True, "compiles": True, "oracle": "409"},
        {"id": "labels-unusual-valid", "source": labels + 'fn main(){println!("{}",transfer(Transfer{to:4,from:9}));}', "valid": True, "compiles": True, "oracle": "904"},
        {"id": "labels-same-type-swapped-invalid", "source": labels + 'fn main(){let from=4;let to=9;println!("{}",transfer(Transfer{from:to,to:from}));}', "valid": False, "compiles": True, "oracle": "409"},
        {"id": "labels-unknown-field-invalid", "source": labels + 'fn main(){let _=Transfer{source:4,to:9};}', "valid": False, "compiles": False, "diagnostic_code": "E0560"},
        {"id": "nominal-valid", "source": nominal + 'fn main(){println!("{}",lookup(UserId(4),InvoiceId(9)));}', "valid": True, "compiles": True, "oracle": "409"},
        {"id": "nominal-unusual-valid", "source": nominal + 'fn main(){println!("{}",lookup(UserId(9),InvoiceId(4)));}', "valid": True, "compiles": True, "oracle": "904"},
        {"id": "nominal-cross-domain-invalid", "source": nominal + 'fn main(){let u=UserId(4);let i=InvoiceId(9);let _=lookup(i,u);}', "valid": False, "compiles": False, "diagnostic_code": "E0308"},
        {"id": "nominal-same-domain-wrong-value", "source": nominal + 'fn main(){let intended=UserId(4);let other=UserId(7);let _=intended;println!("{}",lookup(other,InvoiceId(9)));}', "valid": False, "compiles": True, "oracle": "409"},
        {"id": "nominal-explicit-rewrap-bypass", "source": nominal + 'fn main(){let invoice=InvoiceId(9);println!("{}",lookup(UserId(invoice.0),InvoiceId(9)));}', "valid": False, "compiles": True, "oracle": "409"},
        {"id": "units-nominal-mismatch", "source": units + 'fn main(){let _=send(Milliseconds(2000));}', "valid": False, "compiles": False, "diagnostic_code": "E0308"},
        {"id": "units-wrong-scale-compiles", "source": units + 'fn main(){let ms=Milliseconds(2000);println!("{}",send(Seconds(ms.0 as u32)));}', "valid": False, "compiles": True, "oracle": "2"},
        {"id": "checked-exact-valid", "source": checked + 'fn main(){println!("{}",send(convert(Milliseconds(2000)).unwrap()));}', "valid": True, "compiles": True, "oracle": "2"},
        {"id": "checked-zero-unusual-valid", "source": checked + 'fn main(){println!("{}",send(convert(Milliseconds(0)).unwrap()));}', "valid": True, "compiles": True, "oracle": "0"},
        {"id": "checked-max-unusual-valid", "source": checked + 'fn main(){println!("{}",send(convert(Milliseconds(4294967295000)).unwrap()));}', "valid": True, "compiles": True, "oracle": "4294967295"},
        {"id": "checked-fraction-rejected", "source": checked + 'fn main(){println!("{}",convert(Milliseconds(1500)).is_none());}', "valid": False, "compiles": True, "oracle": "true", "dynamic_rejection": True},
        {"id": "checked-overflow-rejected", "source": checked + 'fn main(){println!("{}",convert(Milliseconds(4294967296000)).is_none());}', "valid": False, "compiles": True, "oracle": "true", "dynamic_rejection": True},
        {"id": "nominal-token-stale-undetected", "source": 'struct Generation(u32); fn authorized(_token:Generation)->bool{true} fn main(){let live=Generation(3);let stale=Generation(2);let _=live.0;println!("{}",authorized(stale));}', "valid": False, "compiles": True, "oracle": "false"},
    ]


def launch(argv, events, timeout=30):
    start = time.monotonic()
    proc = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    event = {"pid": proc.pid, "argv": [str(item) for item in argv]}
    events.append(event)
    try:
        stdout, stderr = proc.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        proc.kill()
        stdout, stderr = proc.communicate()
        event["timed_out"] = True
    event.update({"returncode": proc.returncode, "elapsed_seconds": time.monotonic() - start,
                  "stdout": stdout, "stderr": stderr})
    return event


def run():
    root = Path(__file__).resolve().parent
    build = root / ".build"
    build.mkdir(exist_ok=True)
    rustc = shutil.which("rustc")
    if rustc is None:
        raise RuntimeError("installed rustc unavailable; no installation attempted")
    events = []
    version = launch([rustc, "--version", "--verbose"], events)
    results = []
    with tempfile.TemporaryDirectory(prefix="matrix-", dir=build) as temporary:
        directory = Path(temporary)
        for row in rows():
            source = directory / (row["id"] + ".rs")
            output = directory / row["id"]
            source.write_text(row["source"])
            compilation = launch([rustc, "--edition=2021", "--crate-name", "boundary_probe", str(source), "-o", str(output)], events)
            compiled = compilation["returncode"] == 0
            result = {"id": row["id"], "intent_valid": row["valid"],
                      "source_sha256": hashlib.sha256(row["source"].encode()).hexdigest(),
                      "compiled": compiled, "expected_compiles": row["compiles"],
                      "compile_pid": compilation["pid"],
                      "matched_expectation": compiled == row["compiles"] and not compilation.get("timed_out", False)}
            if compiled:
                runtime = launch([str(output)], events)
                observed = runtime["stdout"].strip()
                oracle_matches = observed == row["oracle"] and runtime["returncode"] == 0
                result.update({"runtime_pid": runtime["pid"], "observed": observed,
                               "independent_expected": row["oracle"], "behavior_oracle_matches": oracle_matches})
                if row.get("dynamic_rejection"):
                    result["classification"] = "dynamically_rejected" if oracle_matches else "unexpected_dynamic_result"
                    result["matched_expectation"] &= oracle_matches
                elif row["valid"]:
                    result["classification"] = "valid_accepted"
                    result["matched_expectation"] &= oracle_matches
                else:
                    result["classification"] = "static_mechanism_undetected_behavior_oracle_caught" if not oracle_matches else "unexpected_invalid_accepted_by_oracle"
                    result["matched_expectation"] &= not oracle_matches and runtime["returncode"] == 0
            else:
                result["classification"] = "statically_rejected"
                result["matched_expectation"] &= ("error[" + row.get("diagnostic_code", "missing") + "]") in compilation["stderr"]
            results.append(result)
    report = {"passed": all(row["matched_expectation"] for row in results),
              "evidence_kind": "installed Rust compiler/runtime boundary checks; no agent trials; no Fire compilation",
              "platform": platform.platform(), "machine": platform.machine(), "cpu_count": os.cpu_count(),
              "rustc_version": version["stdout"], "runner_pid": os.getpid(),
              "compiler_concurrency": 1, "results": results, "process_log": events,
              "source_sha256": {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                                for path in sorted(root.glob("*.py"))}}
    (root / "rust-results.json").write_text(json.dumps(report, indent=2) + "\n")
    return {"passed": report["passed"], "rows": len(results), "classifications": {
        name: sum(row["classification"] == name for row in results)
        for name in sorted({row["classification"] for row in results})}}


if __name__ == "__main__":
    print(json.dumps(run(), indent=2))

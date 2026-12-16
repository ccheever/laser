"""Join the K files, run the real crate and replay the same answers on both targets."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

RUST = Path(os.environ.get("RUST_TREE",".")).resolve()
LASER = os.environ["LASER"]
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "layout-api"
OUT.mkdir(exist_ok=True, parents=True)
os.environ["TMPDIR"] = str(OUT)
API = Path(__file__).resolve().parents[1]
os.chdir(API)
SOURCES = ["shared.lsrk", "vendor/layout/unit/lib.lsrk", "vendor/base/table.lsrk", "core/budget.lsrk", "core/ratio.lsrk", "core/types.lsrk", "core/host.lsrk", "core/lib.lsrk", "core/pages.lsrk", "core/marks.lsrk", "core/radix.lsrk", "core/dense.lsrk", "core/slots.lsrk", "core/retire.lsrk", "core/loans.lsrk", "core/accepted.lsrk", "core/counters.lsrk", "core/map.lsrk", "core/owners.lsrk"]


PIN = (Path(os.environ["KPORT"]) / "compiler-pin" if "KPORT" in os.environ
       else API / "oracle/compiler-pin")


def provenance():
    current=os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or PIN.read_text().strip()
    return {"exact3_pin":os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
            "compiler_pin":current,"passed":False}


def check_pin(evidence):
    current=evidence["compiler_pin"]
    assert current==PIN.read_text().strip(),"compiler changed during gate or stale environment"
    assert current==(API/"oracle/compiler-pin").read_text().strip(),"update the recorded compiler pin"


def run(*args, capture=False, cwd=API, env=None):
    result=subprocess.run(args,cwd=cwd,text=True,env=env,
                          stdout=subprocess.PIPE if capture else None)
    if result.returncode and capture and result.stdout:
        # Verification diagnostics are in stdout even on nonzero exit.
        try:
            data=json.loads(result.stdout)
        except json.JSONDecodeError:
            data=None
        if isinstance(data,dict) and data.get("entry_diagnostics"):
            for entry in data["entry_diagnostics"]:
                print(entry,flush=True)
        elif isinstance(data,dict) and data.get("certification_errors"):
            print(data["certification_errors"],flush=True)
            for detail in data.get("certification_details",[]):
                print(detail,flush=True)
        else:
            print(result.stdout[-1800:],flush=True)
    result.check_returncode()
    return result.stdout


def rust(work=RUST, *opts, env=None, library='exact_layout', edition=2024):
    # Consumers link with plain rustc or -Clto=thin. Emit native objects
    # and keep their bitcode. Leave Cargo's own test profile alone and
    # preserve the target-specific --extern flags of the adapters.
    env = dict(os.environ if env is None else env)
    env.setdefault("CARGO_PROFILE_RELEASE_LTO", "false")
    bitcode = "-Cembed-bitcode=yes"
    if "CARGO_ENCODED_RUSTFLAGS" in env:
        env["CARGO_ENCODED_RUSTFLAGS"] = (env["CARGO_ENCODED_RUSTFLAGS"] + "\x1f" + bitcode).lstrip("\x1f")
    elif "RUSTFLAGS" in env:
        env["RUSTFLAGS"] = (env["RUSTFLAGS"] + " " + bitcode).strip()
    else:
        opts = (*opts, "--config", f'target."cfg(all())".rustflags=["{bitcode}"]')
    artifacts = run("cargo", "build", "--release", "--offline", "--locked",
                    "-p", "exact-layout", "--message-format=json", *opts, cwd=work, capture=True, env=env)
    libs = {a["target"]["name"]: Path(f) for a in map(json.loads, artifacts.splitlines())
            if a["reason"] == "compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    return [f"--edition={edition}", "-Copt-level=3", "-Cpanic=abort", "-Ccodegen-units=1",
            "--extern", f"{library}={libs[library]}",
            *sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})]


def source(path):
    # Keep the published unit snapshot intact. Retire this override
    # once its producer ships a freestanding high product for LLVM 22.
    text = Path(path).read_text()
    if Path(path) == Path("vendor/layout/unit/lib.lsrk"):
        start = text.index("fn lu_product(")
        end = text.index("fn lu_bits(", start)
        if hashlib.sha256(text[start:end].encode()).hexdigest() != "53bdf93a90705483afab88c152201feddcf8380a00ac0ee7c8fe69cc395408fb":
            raise ValueError("review the layout/unit high product before joining a new snapshot")
        text = text[:start] + Path("core/product.lsrk").read_text() + "\n" + text[end:]
    return text


def join(extra=()):
    return "\n".join(source(f) for f in [*SOURCES, *extra])


def verify(path, target):
    data = run(LASER, "verify", path, "--target=" + target, "--lean", "--json", capture=True)
    (OUT / f"{path.stem}-{target}.json").write_text(data)
    report = json.loads(data)
    assert report["ok"] and report["lean_certify_ok"]
    approved = report["lean_approved_sites"]
    total = report["lean_total_sites"]
    print(f"{path.stem} {target} Lean {approved}/{total} approved, {total-approved} residual")
    return dict(approved=approved, total=total, residual=total-approved)


def build(src, target, args):
    data = run(LASER, "build", src, "--target=" + target, "--release", "--lean",
               *args, "--json", capture=True)
    (src.parent / f"{src.stem}-{target}-build.json").write_text(data)
    assert json.loads(data)["ok"]


def generate():
    wire = OUT / "cases.bin"
    os.environ["LA_QUERIES"] = str(OUT / "lookups.txt")
    for observed in [True, False]:
        flags = rust(OUT / "harvest", "--target-dir", OUT / "target-harvest") if observed else rust()
        if observed:
            flags += ["--cfg", "observed", "-Aunused", "-Aunreachable_code"]
        run("rustc", *flags, API / "oracle/check.rs", "-o", OUT / "make", cwd=RUST)
        run(OUT / "make", wire, OUT / "inputs.txt")
    return wire

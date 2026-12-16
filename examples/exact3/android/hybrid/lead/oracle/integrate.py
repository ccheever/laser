"""Install the field adapter only in the disposable package."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import check as c
import integration

root = Path.cwd()
oracle = root / "oracle"
work = c.WORK
cargo = ["cargo","test","--jobs","1","--offline","--locked","-p","exact-android",*c.FEATURES]
env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="2")
adapter_env = dict(env, AH_ADAPTER=str(work), AH_ABI=str(work/"abi"), AH_OVERFLOW_CHECKS="true")


def suite(tree, args, settings, log):
    command = [*cargo, *args]
    c.LOG.append(" ".join(command))
    print("+", log, c.LOG[-1], flush=True)
    stats = integration.suite(tree,command,settings,work/log)
    return stats


def boundaries(tree, adapted):
    package = tree/"android/hybrid"
    shutil.copyfile(oracle/"boundaries.rs",package/"examples/boundaries.rs")
    results = {}
    for checked, debug in [("true","false"), ("false","true")]:
        config = "profile.test.package.exact-android."
        out = c.run(["cargo","run","--jobs","1","--profile","test","--offline","--locked","-p","exact-android",
                     *c.FEATURES,"--config",config+"overflow-checks="+checked,
                     "--config",config+"debug-assertions="+debug,"--example","boundaries"], tree,
                    env=dict(adapter_env if adapted else env,AH_OVERFLOW_CHECKS=checked))
        assert ("attempt to add with overflow" in out) == (checked == "true")
        path = work/f"boundary-{checked}.txt"
        if adapted:
            assert path.read_text()==out, out
        else:
            path.write_text(out)
        results[checked] = len(out.splitlines())
    return results


def install(path, original):
    body = (oracle/"adapter/fields.rs").read_text()
    constants = re.findall(r"^const AH_(\w+): u32=(\d+)$",(root/"traits.lsrk").read_text(),re.M)
    names = re.findall(r"^pub const (\w+):",original,re.M)
    assert names == [key for key, _ in constants]
    adapter = "".join(f"pub const {key}: u32 = {value};\n" for key,value in constants)
    adapter += body + integration.declarations(original)
    path.write_text(adapter)
    return adapter


def probes(tree, path, original, adapter):
    # The control copy alone can substitute a Rust result for a K call.
    # A skipped call makes the paired ABI fault invisible to the Rust test.
    bindings = (work/"abi/hybrid.rs").read_text()
    entries = {
        "pack_traits": ("packed_traits_round_trip","0"),
        "unpack_traits": ("packed_traits_round_trip","false"),
        "decode_utf16_strict": ("utf16_decoder_preserves","-2"),
        "encode_field_hints": ("field_hints_wire_projects","0"),
        **{n: ("e9_reconcile","0") for n in re.findall(r"pub fn (on_\w+)\(", adapter)}
    }
    assert set(entries)==set(re.findall(r"pub fn (\w+)\(",adapter))
    # These two helper calls share a Rust entry point with a second
    # binding. A successful fault in the latter does not test the former.
    helpers = {
        "utf16_window": ("utf16_decoder_preserves", "2"),
        "differences": ("e9_reconcile", "0"),
    }
    guarded = set(helpers)
    altered = adapter.replace("/hybrid.rs", "/faults.rs")
    for name,(case,bad) in entries.items():
        offset = altered.index("{",altered.index(f"pub fn {name}("))+1
        args = re.findall(r"\b(\w+): ",altered[altered.index(f"pub fn {name}("):offset])
        receiver = "self." if name.startswith("on_") else ""
        guard = f'if std::env::var("AH_SKIP").as_deref()==Ok("{name}")'
        altered = altered[:offset] + guard + "{return " + receiver+"stock_"+name+"("+",".join(args)+");}" + altered[offset:]
        symbol = "dispatch" if receiver else name
        guarded.add(symbol)
        pos = bindings.index("{",bindings.index("pub fn ah_fields_"+symbol+"("))+1
        condition = f'std::env::var("AH_FAULT").as_deref()==Ok("{name}")'
        if receiver:
            op = re.search(rf"pub fn {name}\([^{{]+\{{\s*self.step\((\d+)",adapter)[1]
            condition += f" && op=={op}"
        bindings = bindings[:pos] + "if "+condition+"{return Ok("+bad+");}" + bindings[pos:]
    for symbol, (_, bad) in helpers.items():
        start = bindings.index("pub fn ah_fields_"+symbol+"(")
        pos = bindings.index("{",start)+1
        condition = f'std::env::var("AH_FAULT").as_deref()==Ok("{symbol}")'
        bindings = bindings[:pos] + "if "+condition+"{return Ok("+bad+");}" + bindings[pos:]
    called = set(re.findall(r"\bk::ah_fields_(\w+)\s*\(",adapter))
    assert called == guarded, (called-guarded, guarded-called)
    (work/"abi/faults.rs").write_text(bindings)
    bodies = original[original.index("/// Pack editor"):original.index("/// Reference E9")]
    bodies += original[original.index("impl FieldReconcileState"):original.index("#[cfg(test)]")]
    bodies = re.sub(r"pub (?:const )?fn (\w+)",r"fn stock_\1",bodies)
    bodies = bodies.replace("let packed = pack_traits(", "let packed = stock_pack_traits(")
    altered += "\nuse crate::delta::rgba_to_argb;\n"+bodies
    path.write_text(altered)
    try:
        targets = ["--lib","--test","fields_1246"]
        artifacts = c.run([*cargo,*targets,"--no-run","--message-format=json"],tree,env=adapter_env)
        import json
        bins = {a["target"]["name"]:a["executable"] for a in map(json.loads,artifacts.splitlines())
                if a.get("executable") and a["profile"]["test"]}
        refused = []
        for name,(case,_) in entries.items():
            target = "fields_1246" if name=="encode_field_hints" else "exact_android"
            cmd = [bins[target],case]
            fault = dict(adapter_env, AH_FAULT=name)
            for label,settings,fail in [("baseline",adapter_env,False),("fault",fault,True),
                                        ("bypass",dict(fault,AH_SKIP=name),False)]:
                c.LOG.append(f"{target} {case} {label} {name}")
                result = integration.suite(path.parents[1],cmd,settings,work/f"{label}-{name}.log",fail)
                assert result["failed" if fail else "passed"]==1
            refused.append(name)
        helper_faults = []
        for symbol,(case,_) in helpers.items():
            cmd = [bins["exact_android"], case]
            for label,settings,fail in [("baseline",adapter_env,False),
                                        ("fault",dict(adapter_env,AH_FAULT=symbol),True)]:
                c.LOG.append(f"exact_android {case} {label} {symbol}")
                result = integration.suite(path.parents[1],cmd,settings,work/f"{label}-{symbol}.log",fail)
                assert result["failed" if fail else "passed"]==1
            helper_faults.append(symbol)
        return refused, helper_faults
    finally:
        path.write_text(adapter)


def run(tree):
    pkg = tree/"android/hybrid"
    path = pkg/"src/fields.rs"
    original = path.read_text()
    reference = Path(os.environ["RUST_TREE"])/"android/hybrid"
    assert original == (reference/"src/fields.rs").read_text()
    for extra in ("capture", "compare", "harvest"):
        (pkg/"examples"/(extra+".rs")).unlink(missing_ok=True)
    results = {}
    results["stock"] = suite(tree,["--no-fail-fast"],env,"stock.log")
    results["boundary_stock"] = boundaries(tree,False)
    (pkg/"examples/boundaries.rs").unlink()
    adapter = install(path,original)
    for f in reference.rglob("*.rs"):
        copy = pkg/f.relative_to(reference)
        if copy!=path:
            assert copy.read_bytes()==f.read_bytes()
    settings = ["--config","profile.test.package.exact-android.overflow-checks=true"]
    results["adapter"] = suite(tree,[*settings,"--no-fail-fast"],adapter_env,"adapter.log")
    assert results["stock"] == results["adapter"]
    for log in ["stock.log","adapter.log"]:
        lines = (work/log).read_text().splitlines()
        tests = sorted(l for l in lines if l.startswith("test ") and " ... " in l)
        if log=="stock.log":
            stock = tests
        else:
            assert stock == tests
    results["boundary_adapter"] = boundaries(tree,True)
    results["bypass_refused"], results["helper_faults_refused"] = probes(tree,path,original,adapter)
    return results

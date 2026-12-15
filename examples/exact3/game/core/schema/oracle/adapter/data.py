"""Link unmodified data and derive_names tests to the alternate data entry."""
import json
import os
from pathlib import Path
import re
import subprocess

def check_data():
    here = Path(__file__).resolve().parent
    work = Path.cwd()
    game = Path(os.environ["RUST_TREE"])/"game"
    # Corrupt a successful typed return in the generated binding. The
    # alternate entry must actually propagate it to the caller.
    abi = (work/"abi/schema.rs").read_text()
    i = abi.index("Ok(out_ret)",abi.index("pub fn gc_registration_read_rows("))
    altered = work/"typed.rs"
    altered.write_text(abi[:i]+"""
    if std::env::var_os("SCHEMA_ALTER_DATA").is_some() {
        out_ret.code = 1;
        out_ret.at = 37;
    }
    """+abi[i:])
    env = dict(os.environ, SCHEMA_ABI=str(altered), CARGO_PKG_NAME="exact-game-core")
    env.pop("SCHEMA_ALTER_DATA",None)
    libs = [Path(f) for line in Path("cargo.log").read_text().splitlines() if line.startswith("{")
            for f in json.loads(line).get("filenames", [])]
    core = next(p for p in libs if p.name == "libexact_game_core.rlib")
    args = ["rustc", "--edition=2021", *sorted({"-Ldependency="+str(p.parent) for p in libs})]
    proxy = work/"libschema_entry.rlib"
    subprocess.run(args + ["--crate-type=rlib", "--crate-name=schema_entry", "--extern",
                           f"original_core={core}", here/"data.rs","-o", proxy], cwd=game,env=env,check=True)
    env.pop("SCHEMA_TEST_SKIP_DATA",None)
    stats = {}
    for name in ("data","derive_names"):
        binary = work/("entry_"+name)
        source = game/"core/tests"/(name+".rs")
        subprocess.run(args + ["--test", "--extern", f"exact_game_core={proxy}", "-Lnative="+str(work),
                              "-lstatic=schema", source,"-o",binary],cwd=game,env=env,check=True)
        command = [binary, "--nocapture", "--test-threads=1"]
        def observe(settings, suffix):
            run = subprocess.run(command, env=settings, text=True,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            (work/(name+suffix+".log")).write_text(run.stdout)
            run.check_returncode()
            passed = int(re.search(r"test result: ok. (\d+) passed",run.stdout)[1])
            assert passed
            return passed, re.findall("schema row code ([0-9]+)",run.stdout)

        passed,codes = observe(env,"-entry")
        stock,skipped = observe(dict(env, SCHEMA_TEST_SKIP_DATA="1"),"-stock")
        assert passed==stock and codes and not skipped, (name,codes,skipped)
        stats[name] = dict(passed=passed, accepted=codes.count("0"), rejected=len(codes)-codes.count("0"),
                           fallback_passed=stock, fallback_calls=len(skipped))
    assert stats["data"]["accepted"] and stats["data"]["rejected"], stats
    assert stats["derive_names"]["accepted"] and not stats["derive_names"]["rejected"], stats
    # The same public Opt65 decode must pass through the typed adapter too.
    binary = work/"entry_limits"
    subprocess.run(args + ["--extern", f"exact_game_core={proxy}", "-Lnative="+str(work),
                          "-lstatic=schema",here.parent/"limits.rs","-o",binary],cwd=game,env=env,check=True)
    run = subprocess.run([binary],env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    assert run.stdout==Path("stock.log").read_text()
    assert "schema row code 0" in run.stderr
    stats["depth65_returns"]=run.stderr.count("schema row code 0")
    fault = subprocess.run([binary],env=dict(env,SCHEMA_ALTER_DATA="1"),text=True,
                           stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    Path("typed-fault.log").write_text(fault.stdout+fault.stderr)
    assert fault.returncode and "schema row code 1" in fault.stderr and "End { at: 37 }" in fault.stderr
    stats["altered_error"]=re.search(r"End \{ at: \d+ \}",fault.stderr)[0]
    return stats

if __name__ == "__main__":
    print(check_data())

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
    for operation, fault in [("declared","out_ret.code=1; out_ret.at=37;"), ("decode","out_ret.code=1; out_ret.at=37;"), ("encode","out_ret=0;")]:
        start = abi.index("pub fn gc_schema_"+operation+("(" if operation=="declared" else "_args("))
        end = abi.index("Ok(out_ret)", start)
        begin = abi.index("{",start)+1
        abi = abi[:end]+"""
    if std::env::var("SCHEMA_SCALAR_CONTROL").as_deref()==Ok("alter-OP") {
        eprintln!("altered OP");
        FAULT
    }
""".replace("OP",operation).replace("FAULT",fault)+abi[end:]
        abi = abi[:begin]+"""
    if std::env::var("SCHEMA_SCALAR_CONTROL").as_deref()==Ok("skip-OP") {
        eprintln!("skipped OP");
        return Err(LaserError::ContractViolation);
    }
""".replace("OP",operation)+abi[begin:]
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
    env.pop("SCHEMA_SCALAR_CONTROL",None)
    env.pop("SCHEMA_STRUCTURAL",None)
    libs = [Path(f) for line in Path("cargo.log").read_text().splitlines() if line.startswith("{")
            for f in json.loads(line).get("filenames", [])]
    core = next(p for p in libs if p.name == "libexact_game_core.rlib")
    args = ["rustc", "--edition=2021", *sorted({"-Ldependency="+str(p.parent) for p in libs})]
    proxy = work/"libschema_entry.rlib"
    subprocess.run(args + ["--crate-type=rlib", "--crate-name=schema_entry", "--extern",
                           f"original_core={core}", here/"data.rs","-o", proxy], cwd=game,env=env,check=True)
    env.pop("SCHEMA_TEST_SKIP_DATA",None)
    env.pop("SCHEMA_DISCARD_ENTRY",None)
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
        graph = re.findall("schema graph code ([0-9]+)",Path(name+"-entry.log").read_text())
        assert graph==codes and "10" not in graph,(name,graph,codes)
        stats[name]["declared"]=len(graph)
        if name=="data":
            normal = Path("data-entry.log").read_text()
            reads = re.findall("schema scalar read ([0-9]+) (true|false)",normal)
            writes = re.findall("schema scalar write ([0-9]+)",normal)
            assert {("1","false"),("2","false"),("4","true"),("5","true")} <= set(reads)
            assert {"4","5"} <= set(writes)
            assert "schema scalar" not in Path("data-stock.log").read_text()
            previous, old_codes = observe(dict(env,SCHEMA_STRUCTURAL="1"),"-structural")
            assert previous==passed and len(old_codes)==len(codes)+len(reads)
            refused = []
            discards = []
            for op in ("decode","encode","declared"):
                case = ("a_derived_value_round_trips_with_no_tags_on_the_wire" if op=="declared" else
                        "a_float_is_its_bits_with_one_nan_and_a_kept_negative_zero")
                for action, marker in [("skip","skipped"),("alter","altered")]:
                    key = action+"-"+op
                    trial = subprocess.run(command+[case],
                                           env=dict(env,SCHEMA_SCALAR_CONTROL=key),text=True,
                                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
                    Path(key+".log").write_text(trial.stdout)
                    assert trial.returncode and marker+" "+op in trial.stdout and "1 failed" in trial.stdout,key
                    refused.append(key)
                # If the altered answer is dropped the same float test
                # now passes. That must fail the altered-answer condition.
                fallback = subprocess.run(trial.args,env=dict(env,SCHEMA_SCALAR_CONTROL="alter-"+op,
                                          SCHEMA_DISCARD_ENTRY=op),stdout=subprocess.PIPE,
                                          stderr=subprocess.STDOUT,text=True,check=True)
                Path("discard-"+op+".log").write_text(fallback.stdout)
                assert "altered "+op in fallback.stdout and "discarded "+op in fallback.stdout
                assert "1 passed" in fallback.stdout
                discards.append(op)
            stats["scalar"]=dict(discard_refused=discards,reads=reads,writes=writes,refused=refused,structural_calls=len(old_codes))
    assert stats["data"]["accepted"] and stats["data"]["rejected"], stats
    assert stats["derive_names"]["accepted"] and not stats["derive_names"]["rejected"], stats
    # The same public Opt65 decode must pass through the typed adapter too.
    binary = work/"entry_limits"
    subprocess.run(args + ["--extern", f"exact_game_core={proxy}", "-Lnative="+str(work),
                          "-lstatic=schema",here.parent/"limits.rs","-o",binary],cwd=game,env=env,check=True)
    run = subprocess.run([binary],env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    assert run.stdout==Path("stock.log").read_text()
    assert "schema graph code 10" in run.stderr and "schema row code 0" in run.stderr
    stats["depth65_returns"]=run.stderr.count("schema row code 0")
    fault = subprocess.run([binary],env=dict(env,SCHEMA_ALTER_DATA="1"),text=True,
                           stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    Path("typed-fault.log").write_text(fault.stdout+fault.stderr)
    assert fault.returncode and "schema row code 1" in fault.stderr and "End { at: 37 }" in fault.stderr
    stats["altered_error"]=re.search(r"End \{ at: \d+ \}",fault.stderr)[0]
    fallback = subprocess.run([binary],env=dict(env,SCHEMA_ALTER_DATA="1",SCHEMA_DISCARD_ENTRY="rows"),
                              text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    assert fallback.stdout==Path("stock.log").read_text()
    assert "schema row code 1" in fallback.stderr and "discarded rows" in fallback.stderr
    stats["discard_rows_refused"]=True
    return stats

if __name__ == "__main__":
    print(check_data())

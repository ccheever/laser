from run import *
from groups import combined

def check_million():
    target=Path("controls/million.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    os.environ["CARGO_PROFILE_TEST_OPT_LEVEL"]="3"
    os.environ["CARGO_PROFILE_TEST_DEBUG_ASSERTIONS"]="true"
    owner.mkdir(exist_ok=True)
    build=combined()
    link=binding(combined=True)
    results={}
    for which,native in (("reference",None),("parity",link)):
        root=workspace(which)
        stats,log=suite(which,"block",native,["--test","features","a_million_clamped_lines"],harness=["--ignored"])
        line,=re.findall(rb"unclamped: ([^\n]+)",log)
        print(line.decode(),flush=True)
        assert stats["passed"]==1
        results[which]={"suite":stats,"output":line.decode()}
    def signature(s):
        return re.sub(r"[0-9.]+(?:ns|µs|ms|s)(?=[,)])","time",s["output"])
    assert signature(results["reference"])==signature(results["parity"]),results
    assert compiler_pin()==pin
    target.write_text(json.dumps(dict(profile="test with opt-level 3 and debug assertions",compiler_pin=pin,combined=build["sha256"],results=results,commands=commands),indent=2)+"\n")

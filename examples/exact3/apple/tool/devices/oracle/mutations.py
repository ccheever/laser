import json
import subprocess
from pathlib import Path

# Each seeded variant must still build and fail a named oracle assertion.
seeds = [
    ("positive PID","pid>0","pid>1"),
    ("label","iOS ","ios "),
    ("predicate","processID ==","processID !="),
    ("version","if i<2: return none","if i<3: return none"),
    ("phone","b\"iPhone\"","b\"iphone\""),
    ("state","b\"Booted\"","b\"booted\""),
    ("availability","t.at(flag).tag==8","t.at(flag).tag==12"),
    ("type support","supportedDeviceTypes","supportedDeviceType"),
    ("version requirement","if version.tag!=6","if version.tag==6"),
    ("build requirement","if build.tag!=6","if build.tag==6"),
    ("syntax","trailing comma","extra comma"),
    ("pin","iOS-26-5","iOS-26-4"),
    ("pool", "member==1 or at_devices_prefix", "member==2 or at_devices_prefix"),
    ("age", "v.major<16", "v.major<=16"),
    ("availability flag", "t.at(available).tag==12","t.at(available).tag==8"),
    ("substring", "best==1 and distinct","best==2 and distinct"),
    ("app tie", "if installed==1", "if installed==2"),
    ("remembered", "return a.remembered","return c.remembered"),
    ("numeric order","return x.minor>y.minor","return x.minor<y.minor"),
    ("default state",'b"\\"Shutdown\\""','b"\\"Booted\\""'),
    ("empty inventory","no available iOS 16+ simulator was found","no simulator was found"),
    ("no match","simulator matches","simulator matched"),
]


def check(source, tests, work, laser, native, run):
    result = {}
    js = str(Path("oracle/wasm.js").resolve())
    for name, old, new in seeds:
        assert old in source, old
        (work / "bad.lsrk").write_text(source.replace(old,new,1) + tests)
        run([laser,"build","bad.lsrk","--dev","--lean","--target=wasm32","-o","bad.wasm"],env=native)
        p = subprocess.run(["node",js,str(tests.count("pub fn test_")),"bad.wasm"],cwd=work,capture_output=True,text=True)
        if not p.returncode or "Error: laser_test_at_devices_" not in p.stderr:
            raise RuntimeError(f"{name} survived or did not fail an assertion: {p.stderr[-750:]}")
        result[name] = p.stderr.split("Error: laser_test_at_devices_")[1].split()[0]
    print(len(result),"mutations refused",flush=True)
    return result

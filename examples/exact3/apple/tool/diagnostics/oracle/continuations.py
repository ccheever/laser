"""Expected private child requests and host refusal transitions."""
import json

def probes():
    rows = [
        (35,["cli.unexpected-argument/x.contract"],["app","cli.unexpected-argument","cli.unexpected-argument/x.contract"]),
        (35,["named"],["app","named",None]),
        (35,[""],["cli.unexpected-argument","--app requires a non-empty app name or .contract path"]),
        (60,[0],"target/skelios/qualification-envelope.json"),
        (61,[0],"apps/hello/app.contract"),
        (62,[0],["git",["rev-parse","HEAD"]]),
        (63,[0],"artifact path missing"),
        (64,["missing"],"cannot start cargo: missing; install the pinned toolchain"),
        (65,["missing"],["qualification wrote no envelope: missing; ",2]),
        (66,["exit status: 6"],"input-check refused the optimized host inputs (exit status: 6)"),
        (67,["check","denied"],"run check: denied; rerun prebuild host"),
        (68,["artifact","missing"],"read artifact artifact: missing"),
        (30,["build","device"],["build",0,None,None]),
        (30,["build","simulator","development","development","reference"],["build",7,None,None]),
        (30,["build","device","tier2"],["build_tier2",0,None,None]),
        (30,["build","device","--app","demo"],["build_app",0,"demo",None]),
        (30,["build","device","--app","dir/x.contract"],["build_app_from",0,"dir","dir/x.contract"]),
        (30,["build","device","--app","demo","core-seed"],["build_app_core_seed",0,"demo",None]),
        (30,["build","simulator","core","--app","foo"],["build_app_core",1,"foo",None]),
        (30,["build","device","--app","a/b.contract","core"],["build_app_core_from",0,"a","a/b.contract"]),
        (30,["prebuild","host"],["prebuild_host"]),
        (30,["test","host"],["test_host"]),
        (30,["test","simulator"],["qualify"]),
        (30,["prebuild","simulator","--ibex-carrier"],["prebuild_ibex_carrier",1]),
        (30,["prebuild","device"],["prebuild",0]),
        (30,["pack-dev-sim","dir"],["pack-dev-sim","dir",None]),
        (30,["pack-dev-device","dir","--commit","abc"],["pack-dev-device","dir","abc"]),
        (34,["pack-dev-device","out","abc"],[{"commit":"abc","manifest":"out"},"Packed unsigned dev-device host at out"]),
        (34,["prebuild_host",None],[{"prebuilt":True},"The optimized host inputs are prebuilt."]),
        (34,["test_host",None],[{"checked":True},"The optimized host inputs pass input-check."]),
        (34,["prebuild",None],[{"prebuilt":True},"The Rust catalogue is prebuilt."]),
        (34,["prebuild_ibex_carrier",None],[{"ibexCarrier":True,"prebuilt":True},"The opt-in ibex-carrier archives are prebuilt."]),
        (50,["ios",None,dict(simulator=True,development=False,reference=True)],["build_preparing",True,False,True]),
        (51,["ios","hello"],["qualify"]),
        (52,[{"findings":[],"artifacts":[{"path":"app"}]},None],["artifacts",["app"],None,None,"The Apple simulator qualification ran.",[]]),
        (52,[{"findings":[],"artifacts":{"path":"wrong"}},None],["artifacts",[],None,None,"The Apple simulator qualification ran.",[]]),
        (52,[{},None],["invalid_findings"]),
        (52,[{"findings":[],"artifacts":[{"path":"out"},{}]},None],["artifacts",["out",None],None,None,"The Apple simulator qualification ran.",[]]),
        (52,[{"findings":[]},"exit status: 1"],["artifacts",[],"simulator test exited exit status: 1 without findings; inspect its test output"]),
        (52,[{"findings":[{}],"result":123},"exit status: 1"],["artifacts",[],None,123,"The Apple simulator qualification ran.",[{}]]),
    ]
    # terminate: the refusal text of kill(1) may arrive on either stream,
    # and a near miss stays a refusal.
    kills = [
        (["/bin/kill",["-TERM","1"],"exit status: 1","","Operation not permitted",None,False],[4,"/bin/kill -TERM 1 refused (exit status: 1):\n\nOperation not permitted"]),
        (["/bin/kill",["-TERM","2147483646"],"exit status: 1","","No such process",None,False],[0,""]),
        (["/bin/kill",["-TERM","5"],"exit status: 1","kill: No such process\n","",None,False],[0,""]),
        (["/bin/kill",["-TERM","6"],"exit status: 1","","No such proces",None,False],[4,"/bin/kill -TERM 6 refused (exit status: 1):\n\nNo such proces"]),
        (["/bin/kill",["-TERM","3"],"exit status: 0","","",None,True],[0,""]),
        (["/bin/kill",["-TERM","3"],"exit status: 0","No such process","",None,True],[0,""]),
        (["/bin/kill",["-TERM","4"],"","","","No such process (os error 3)",False],[3,"cannot start /bin/kill: No such process (os error 3); install the pinned toolchain and the Xcode SDK"]),
    ]
    def lit(v):
        return "b"+json.dumps(json.dumps(v,separators=(",",":")))
    from check import run_case
    killed="".join(f"\npub fn test_at_kill_{i}() -> bool:\n\tfacets fuel\n"+run_case(42,a,w) for i,(a,w) in enumerate(kills))
    return killed+"".join(f"\npub fn test_at_request_{i}() -> bool:\n\tfacets fuel\n\treturn at_diagnostics_expect(m: {m}, s: {lit(s)}, want: {lit(w)})\n" for i,(m,s,w) in enumerate(rows))

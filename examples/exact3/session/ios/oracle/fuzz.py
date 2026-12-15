import os, json, subprocess
from pathlib import Path
from workspace import work,tree,workspace,config
def compile_args(log):
    packages=set()
    for line in log.splitlines():
        m=json.loads(line)
        if m.get("reason")!="compiler-artifact": continue
        for name in m["filenames"]:
            p=Path(name)
            if p.suffix!=".rlib": continue
            packages.add(p.parent)
            if m["target"]["name"]=="serde_json": serde=p
    body=(tree/'session/ios/src/pool.rs').read_text()
    code='struct Row {id:String}\nstruct Pool;\nimpl Pool {\n'
    code+=body[body.index('    fn container('):body.index('    fn inventory(')]+'}\n'
    src=work/'fuzz.rs'
    src.write_text(code+Path("oracle/fuzz.rs").read_text())
    return ["rustc","--edition=2021","-O",src,"--extern",f"serde_json={serde}",
            *["-Ldependency="+str(p) for p in sorted(packages)],"-Lnative="+str(work),"-lstatic=ios","-o",work/"fuzz"]
if __name__=="__main__":
    os.environ["IOS_ABI"]=str(work/'ios.rs')
    subprocess.run(compile_args((work/'cargo.jsonl').read_text()),check=True)
    subprocess.run([work/'fuzz'],check=True)

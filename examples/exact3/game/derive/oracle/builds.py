"""Compile the pinned macros under real build flags and include files."""
from native import work,json,os,sp,Path
from replay import lit
def harvest(cmd=None):
    if cmd is None: cmd=json.loads((work/"rustc.json").read_text())
    rows=work/"look.inc"
    source=work/"build_case.rs"
    env={k:v for k,v in os.environ.items() if not k.startswith("EXACT_LOOK_")}
    env["CARGO_PKG_NAME"]="gdr-oracle"
    source.write_text("pub const LOOK: Option<exact_game_core::authoring::LookBake> = exact_game_derive::look_bytes!();")
    answers=[]
    for package,digest in [("", ""),("gdr-oracle",""),("gdr-oracle","-1"),("gdr-oracle","18446744073709551616"),("gdr-oracle","+09"),("other","9"),("gdr-oracle","8")]:
        rows.write_text(f'("{package}",9,&[])')
        if package: env["EXACT_LOOK_ROWS_GDR_ORACLE"]=str(rows)
        if digest: env["EXACT_LOOK_DESCRIPTION_GDR_ORACLE"]=digest
        p=sp.run(cmd+[source,"--crate-type=lib","--emit=metadata","-o",work/"out.rmeta"],env=env,capture_output=True,text=True)
        if p.returncode:
            code=next((n for s,n in [("missing EXACT_LOOK_DESCRIPTION",3),("look rows name another package",4),("look rows name another description",5)] if s in p.stderr),None)
            assert code,p.stderr
        else: code=int(bool(package))
        answers.append(f"B|{package}|{digest}|{code}")
    source.write_text('fn main(){let mut x=0; exact_game_derive::development!{x+=1;} println!("{x}");}')
    for debug in (0,1):
        for enabled in (0,1):
            flags=["--cfg","exact_game_development"] if enabled else []
            sp.run(cmd+[source,"-Cdebug-assertions="+("yes" if debug else "no"),*flags,"-o",work/"build_case"],env=env,check=True)
            value=sp.check_output([work/"build_case"],text=True).strip()
            answers.append(f"D|{debug}|{enabled}|{value}")
    return "\n".join(answers)+"\n"
def vectors():
    lines=["pub fn test_build_flags() -> bool:"]
    for line in Path("oracle/builds.txt").read_text().splitlines():
        kind,x,y,result=line.split("|")
        boolean=lambda k:str(bool(int(k))).lower()
        if kind=="D":
            lines.append(f"\tif gdr_development(debug: {boolean(x)}, enabled: {boolean(y)})!={boolean(result)}: return false")
        else:
            lines.append(f'\tif gdr_bake(present: {str(bool(x)).lower()}, delivery: false, package_name: b"gdr-oracle", actual: {lit(x.encode())}, digest: {lit(y.encode())}, expected: 9)!={result}: return false')
    return "\n".join(lines+["\treturn true",""])
if __name__=="__main__": print(harvest(),end="")

def stress(short=False):
    args=["rustc","--edition=2021","-O","oracle/build_stress.rs","--cfg","gdr_fragment_test","-L",work,"-lstatic=gdr","-o",work/"build_stress"]
    if short: args+=["--cfg","short"]
    sp.run(args,check=True)
    count=int(sp.check_output([work/"build_stress"],text=True))
    assert short or count>=1000000
    return count

from native import work,sp,json,Path,os
def overflow():
    rust=json.loads((work/"rustc.json").read_text())
    (work/"data.rs").write_bytes((Path(os.environ["RUST_TREE"])/"game/derive/src/data.rs").read_bytes())
    (work/"overflow.rs").write_bytes(Path("oracle/overflow.rs").read_bytes())
    count=0
    for debug in ("yes","no"):
        for checked in ("yes","no"):
            sp.run(rust+[work/"overflow.rs","-Copt-level=0",f"-Cdebug-assertions={debug}",f"-Coverflow-checks={checked}","-L",work,"-lstatic=gdr","-o",work/"overflow"],check=True)
            count+=sp.check_output([work/"overflow",checked],text=True).splitlines().count("compared")
    return count
if __name__=="__main__": print(overflow())

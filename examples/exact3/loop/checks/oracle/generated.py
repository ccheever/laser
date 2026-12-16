import json, shutil
from pathlib import Path

def compare(tree, d, run):
    src=tree/"loop/src"
    base=src/"checks"
    c=(src/"checks.rs").read_text()
    f=(base/"format.rs").read_text()
    cache=(base/"file_cache.rs").read_text()
    dec=(base/"declared.rs").read_text()
    expr=dec[dec.index("let include ="):dec.index("let mut findings")]
    original="\n".join([c[c.index("fn is_binary"):c.index("struct Patterns")],
        c[c.index("fn reserved"):c.index("fn generators(")],
        cache[cache.index("fn is_digest"):cache.index("fn read_pack")],
        f[f.index("fn unified_old_lines"):],dec[dec.index("fn normalize"):],
        "fn original_regex()->Regex {"+expr+"include}"])
    host=c.split('"internal-host",',1)[1].splitlines()[1].strip().rstrip(',')
    fixed=[host]+[c.split(name+": Regex::new(",1)[1].split(".unwrap()",1)[0].strip().rstrip(")").strip().rstrip(",") for name in ["legal","trailer","author"]]
    original+="\nfn privacy_regex()->[Regex;4] {["+",".join("Regex::new("+e+").unwrap()" for e in fixed)+"]}"
    (d/"original.rs").write_text(original)
    shutil.copy(base/"substitutes.rs",d)
    shutil.copy("oracle/generated.rs",d)
    shutil.copy(d/"abi/checks.rs",d)
    args=["cargo","build","--offline","--locked","--release","-p","regex","--message-format=json"]
    result=run(args,tree)
    libs=[Path(p) for line in result.splitlines() if line.startswith("{") for p in json.loads(line).get("filenames",[]) if p.endswith(".rlib")]
    deps=sorted({p.parent for p in libs})
    regex=next(str(p) for p in libs if p.name.startswith(("libregex-","libregex.")))
    run(["rustc","--edition=2021","-O","-Cpanic=abort","generated.rs","--extern","regex="+regex,"-L.","-lstatic=checks"]+["-Ldependency="+str(p) for p in deps],d)
    n=int(run([d/"generated"],d))
    assert n>=1000000
    return dict(cases=n,seed=0x1f0c3100,command="oracle/generated.py + rustc -O generated.rs against libchecks.a")
if __name__=="__main__":
    from check import work,tree,run
    print(compare(tree,work/"stage",run))

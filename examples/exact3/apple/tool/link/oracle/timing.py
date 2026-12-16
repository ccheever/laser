import json,random,statistics,subprocess,re,sys
from pathlib import Path

def measure(work,run):
    import sections,os
    code,_=sections.project(Path(os.environ["RUST_TREE"])/"apple/tool")
    make=code[code.index("let ctx=SwiftLinkInputs"):code.index("let mut sources=")]
    code=code[:code.index("fn main()")].replace("crate::selection::","self::selection::")
    code+="pub fn scan(symbols:&str)->Result<()> { let f=[0u8;103]; let parts=[\"\";5]; "+make+" verify(&ctx,symbols) }"
    (work/"rust_probe.rs").write_text(code)
    (work/"bench.rs").write_bytes(Path("oracle/bench.rs").read_bytes())
    run("rustc","--edition=2021","-Awarnings","-O","bench.rs","-L",".","-lstatic=link","-o","bench")
    mac=sys.platform=="darwin"
    p=subprocess.run(["/usr/bin/time","-l" if mac else "-v","./bench"],cwd=work,capture_output=True,text=True,check=True)
    peak=int(re.search(r"(\d+)\s+maximum resident" if mac else r"Maximum resident set size \(kbytes\): (\d+)",p.stderr)[1])
    data={"combined_peak_bytes":peak if mac else peak*1024,"columns":["rust_ns","k_ns","rust_control_ns"]}
    groups={}
    for line in p.stdout.splitlines():
        print(line)
        name,*ns=line.split()
        groups.setdefault(name,[]).append(list(map(int,ns)))
    for name,rows in groups.items():
        rng=random.Random(42)
        ratios=[k/r for r,k,c in rows]
        boot=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for i in range(5000))
        data[name]=dict(pairs=rows,median=statistics.median(ratios),interval=[boot[124],boot[4874]],
                        control=statistics.median(c/r for r,k,c in rows))
    print(data["combined_peak_bytes"])
    Path("baseline.json").write_text(json.dumps(data,indent=2)+"\n")

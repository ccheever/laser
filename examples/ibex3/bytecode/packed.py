"""@ref LLP 0046.044.009#revision — retain the independent wide oracle."""
import json
from live import require


def project(w, file):
    rows = []
    high = lambda col: any(v for i, v in enumerate(col) if i % 4)
    for line in (w/(file+".cases")).read_text().splitlines():
        g,e,d,u,x,y,p,sep,count,a,b = line.split()
        cols = list(map(json.loads,(d,u,x,y,a,b)))
        n = len(json.loads(g))
        if any(len(c)!=n for c in cols) or any(map(high,cols[1:4])):
            continue
        require(not any(map(high,cols[4:])), "unexpected high output")
        d,u,x,y,a,b = (json.dumps(c[::4],separators=(",",":")) for c in cols)
        rows.append(" ".join([g,e,d,u,x,y,p,sep,count,a,b]))
    require(len(rows)=={"accepted":555,"all":574}[file], "projection coverage changed")
    m = (1<<32)-1
    err = (1<<64)-1
    g = f"[{m},{m},0,2,{m},{m},2,2]"
    bits = (1<<63)+1
    for reg in [0,63,64,255,256,m]:
        value = bits & ~(1 << reg) if reg < 64 else bits
        rows.append(f"{g} [4,{reg}] [0,0] [0,{bits}] [0,0] [0,0] 3 => 2 [{value},{bits}] [{value},0]")
    rows.append(f"{g} [4,0] [0,0] [0,1] [0,1] [0,0] 3 => {err} [0,1] [0,0]")
    if file == "all":
        for bad in ["[1,0]","[8,1]","[4]"]:
            rows.append(f"{g} {bad} [0,0] [0,1] [0,0] [0,0] 3 => {err} [0,0] [0,0]")
        rows.append(f"{g} [4,0] [0] [0,1] [0,0] [0,0] 3 => {err} [0,0] [0,0]")
    name = "packed_"+file
    (w/(name+".cases")).write_text("\n".join(rows)+"\n")
    return name, len(rows)


def combine(w):
    # The same loan may serve both methods only for an identical generated
    # validator, writer, slice mapping and borrowing signature.
    from alternatives import edit, HERE
    require((w/"authored_writer.in").read_bytes()==(w/"packed_writer.in").read_bytes(),
            "different writer boundary")
    wide = (w/"authored.rs").read_text()
    narrow = (w/"packed.rs").read_text()
    end = "}\n#[derive(Debug,PartialEq,Eq)]"
    begin = "#[inline]\npub unsafe fn enter("
    methods = narrow[narrow.index(begin):narrow.index("#[inline]\npub unsafe fn rescan(")]
    methods = edit(methods,"fn enter(","fn packed(")
    (w/"authored.rs").write_text(edit(wide,end,methods+end))
    (w/"packed_pairs.rs").write_bytes((HERE/"packed_pairs.rs").read_bytes())


def probe(w, source, cc):
    # Exercise the actual local adapter with observation off. Replace
    # the final call with a marker. No malformed case may reach it.
    from alternatives import HERE, edit
    import subprocess
    local = source.split("int check_local(",1)[1].split("uint64_t laser_inner(",1)[0]
    require(local.count('fail("row extent")')==9, "lost row checks")
    stub = source.split("\n#ifdef LASER_WRITER_METHOD\n",1)[0]
    stub = edit(stub,"return physical(v,ptr,observe);","return 17;")
    stub = edit(stub,"exit(1);","exit(expected && !strcmp(expected,why) ? 0 : 1);")
    stub = "static const char *expected;\n"+stub
    (w/"extent_probe.c").write_text(stub+(HERE/"packed_probe.c").read_text())
    subprocess.run([*(a for a in cc if a!="-c"),"extent_probe.c","packed_leaf.o",
                    "-Wl,-dead_strip","-o","extent_probe"],check=True)
    for case in range(13):
        subprocess.run([w/"extent_probe",str(case)],check=True)

"""Native replay from committed vectors alone, suitable for kmutate copies."""
import os,sys,subprocess,tempfile,re,shutil,lzma
from pathlib import Path
from vectors import unpack,literal
from arms import assemble
def checks(group):
    if group=="wire_pages":return Path("oracle/wire_pages.lsrk").read_text()
    if group=="chunks":return Path("oracle/chunk_tests.lsrk").read_text()
    if group=="evidence": return checks("judge")+Path("oracle/rows.lsrk").read_text()
    if group=="pages": return Path("oracle/pages.lsrk").read_text()
    if group=="admit": return Path("oracle/api.lsrk").read_text()+Path("oracle/diagnostics.lsrk").read_text()
    if group=="wide": return Path("oracle/wide.lsrk").read_text()
    if group=="sessions": return checks("fixture")+Path("oracle/overflow.lsrk").read_text()
    if group=="fixture":
        return Path("oracle/samples.lsrk").read_text()+Path("oracle/session_tests.lsrk").read_text()
    parts=[Path("oracle/"+name+".lsrk").read_text() for name in ["threshold","replay","reports","edges"]]
    for i,row in enumerate(unpack(lzma.decompress(Path("oracle/records.xz").read_bytes()))):
        a,b,c=[literal(x+b"\n" if x and x!=b"!panic" else x) for x in row[7:]]
        parts.append(f'pub fn test_all_{i}() -> bool:\n\tlet s={literal(row[0])}\n\tif not gm_replay_frames(s:, expected: {literal(b"".join(row[1:7]))}): return false\n\treturn gm_replay_reports(s:, a: {a}, b: {b}, c: {c})\n')
    return "".join(parts)
def main(group):
    body=assemble("fixture.order" if group in ("sessions","fixture","chunks","wire_pages") else "order")
    if group=="pages": body+=Path("pages.lsrk").read_text().replace("pub record ","record ")
    if group=="admit": body+=Path("admit.lsrk").read_text()
    if group=="wide": body+=Path("wide.lsrk").read_text()
    data=checks(group)
    names=re.findall(r'^pub fn (test_\w+)\(',data,re.M)
    assert names and len(names)==len(set(names))
    root=Path(os.environ["CARGO_TARGET_DIR"])
    root.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root) as folder:
        t=Path(folder)
        if sys.platform=="darwin":
            (t/"ld64.lld").symlink_to(subprocess.check_output(["xcrun","--find","ld"],text=True).strip())
            os.environ["PATH"]=folder+os.pathsep+os.environ["PATH"]
        src=t/"replay.lsrk"
        src.write_text(body+data+"\npub fn gm_replay() -> u32:\n"+"".join(f"\tif not {n}(): return {i}\n" for i,n in enumerate(names,1))+"\treturn 0\n")
        result=subprocess.check_output([os.environ["LASER"],"run",src,"--entry","gm_replay"],text=True)
        if result.strip()!="0":sys.exit("mismatch in "+names[int(result.strip())-1])
        print(len(names),"cases")
if __name__=="__main__": main(sys.argv[1])

"""Repeat surviving kmutate substitutions on the expanded focused tests."""
from pathlib import Path
import csv, os, re, subprocess, sys, tempfile
from subset import subset
from modules import local

files = sorted(Path().glob("vendor/*/**/*.lsrk"))+sorted(Path().glob("*.lsrk"))
vectors = Path("oracle/vectors.txt").read_text()
def test(name, src):
    code=local("\n".join(src if f==name else f.read_text() for f in files))
    with tempfile.TemporaryDirectory() as d:
        path=Path(d)/"case.lsrk"
        path.write_text(subset(code,vectors,name.stem))
        p=subprocess.run([os.environ["LASER"],"test",path],text=True,timeout=600,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if p.returncode==0 and name.stem=="host":
            from native_fault import host_answer
            return "passed" if host_answer(code,d) else "refused"
    if p.returncode==0: return "passed"
    if "FAIL test_" in p.stdout: return "refused"
    raise RuntimeError(p.stdout[-500:])

for table in sys.argv[1:]:
    seen=set()
    with open(table) as f:
        for row in csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE):
            if row["result"]=="refused": continue
            name=Path(row["file"])
            src=name.read_text()
            if name not in seen:
                assert test(name,src)=="passed", name
                seen.add(name)
            line=int(row["line"])
            old=row["was"]
            new=row["became"].replace("(removed)","")
            lines=src.splitlines(keepends=True)
            # Preserve the first campaign verbatim and relocate the affected
            # expressions when repeating it on the post-audit sources.
            if name.stem=="paint" and 59<=line<=82 and old not in lines[line-1]:
                line+=1  # decoder progress check
            if Path(table).name=="mutation-results.tsv":
                if name.stem=="grid" and line in (40,95,98,100,179):
                    line+=34
                if name.stem=="input" and line==84:
                    old=old.replace("list.eq_at(start,chord)","term_match(s: list,at: start,word: chord)")
            # The minimum sample width is now shared by both axes.
            if name.stem=="image" and line==187 and old=="xb<=xa":
                old="end<=start"
                line=next(i for i,s in enumerate(lines,1) if old in s)
            key=(name,line,old,new)
            if key in seen: continue
            seen.add(key)
            body=lines[line-1]
            assert old in body, (name,line,old,body)
            match=re.escape(old)
            if old.isdigit() or old in ("and","or","not","false","true"): match=r"\b"+match+r"\b"
            # kmutate prints a line but no column. Check every identical token.
            for m in re.finditer(match,body):
                lines[line-1]=body[:m.start()]+new+body[m.end():]
                print(name,line,m.start()+1,old,new,test(name,"".join(lines)),sep="\t",flush=True)

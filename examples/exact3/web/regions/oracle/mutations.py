"""Seed independent faults and demand a runtime witness for each one."""
import csv,json,os,re,subprocess as sp
from pathlib import Path
from laser_report import complete

# Use small witnesses for turnaround. The normal replay checks every
# witness before any mutant runs, including on wasm32.
faults=[
    ("if tag>8: return -3\n\t\tif depth==0:","if tag>9: return -3\n\t\tif depth==0:","probe_tag9"),
    ("if end<0: return -3\n\t\t\t\tlet width", "if false: return -3\n\t\t\t\tlet width", "literal_marker"),
    ("if end<0: return -3\n\t\t\t\tdepth-=", "if false: return -3\n\t\t\t\tdepth-=", "literal_marker"),
    ("if not web_regions_valid(kernel) or not web_regions_valid(capture):","if not web_regions_valid(kernel) and not web_regions_valid(capture):","boot_failures"),
    ("if hints.len==0: count=0","if hints.len<=1: count=0","loader_1"),
    ("if redirects or not press:","if redirects and not press:","boot161"),
    ("start: as_u32(first)+needle.len","start: as_u32(first)+1","empty_matches"),
    ("let bits=as_u64(lo)|(as_u64(hi)<<32)","let bits=as_u64(hi)|(as_u64(lo)<<32)","values34"),
    ("if pos==dst.len: return -1\n\t\tdst[pos]=c","if pos>dst.len: return -1\n\t\tdst[pos]=c","limits"),
    ("if s.len>dst.len-pos:","if s.len>=dst.len-pos:","limits"),
    ("if cells>0 and","if cells>1 and","values33"),
    ("let limit=as_u64(kernel.len)*6+2","let limit=as_u64(kernel.len)*6","empty_kernel"),
    ("or depth>=30","or depth>=2","nested_markers"),
    ("if level.object and level.left%2==0 and tag!=3:","if false:","object_key"),
    ("if lo>values.len/3:","if lo>values.len/3+1:","count_before_capacity"),
    ("if detail.len==0: return -1\n\tif not web_regions_valid(src)","if false: return -1\n\tif not web_regions_valid(src)","no_detail"),
    ("if n<0: return false\n\tpos+=as_u32(n)", "if n<0: return true\n\tpos+=as_u32(n)", "decimal_capacity"),
    ("if c!=32 and c!=9 and c!=13: last=pos","if c!=32 or c!=9 and c!=13: last=pos","trim_compact"),
    ("if values.len%3!=0: return -3","if false: return -3","incomplete_cell"),
    ("if i==available or not buf.push(0): return false","if i==available or not buf.push(0): return true","quote_short"),
    ("if as_u64(available)>bound:","if false:","quote_short"),
    ("if n<0: return false\n\tlet k=web_escape_inline_script","if false: return false\n\tlet k=web_escape_inline_script","quote_short"),
    ("if direct<0: return 5","if direct<0: return 6","guard_vm"),
    ("if inactive: return as_i64(top)","if inactive: return as_i64(count)","pending_views"),
    ("if authored<2: return false","if authored<=2: return false","publication_facts"),
    ("if end-p>=6 and ops[p+3]==12","if end-p<6 and ops[p+3]==12","name_projection"),
    ("if needs<0: return 8","if needs<=0: return 8","draft_stages"),
    ("if spans[i*3]!=4: continue","if spans[i*3]==4: continue","router_derive"),
    ("selected: as_u8((flags>>0)&1)","selected: as_u8((flags>>1)&1)","custom"),
    ("if detail==5 and", "if detail==6 and", "diagnostic"),
    ("if cells%3==0 and", "if cells%3!=0 and", "values"),
    ("if not prop or not href:","if not prop and not href:","scalar_decisions"),
    ("if not dynamic:\n\t\tif visits.len","if dynamic:\n\t\tif visits.len","stack_bounds"),
    ("if digest.len<44:", "if digest.len<=44:", "map"),
    ("pos+=43","pos+=42","chunk"),
    ("if ops[p+3]!=33 or ops[p+4]!=16 or ops[p+6]!=12","if ops[p+3]!=33 and ops[p+4]!=16 or ops[p+6]!=12","near_direct"),
    ("if not web_regions_put(edit dst:, edit pos:, s: href):","if true:","scalar_href"),
    ("if i<as_i64(at): return -3","if i<=as_i64(at): return -3","loader_0"),
    ("if i>=0 and i<as_i64(at):","if false:","overlap_104"),
    ("needle.len)>=0","needle.len)>99999","loader_"),
    ("if mask!=0:","if mask==0:","boot"),
    ("if close.len>script.len or","if close.len>script.len and","bad_continuation"),
    ('if not web_regions_put(edit dst:, edit pos:, s: b";"): return -1\n\tif not web_regions_put(edit dst:, edit pos:, s: b"export default function',
     'if web_regions_put(edit dst:, edit pos:, s: b";"): return -1\n\tif not web_regions_put(edit dst:, edit pos:, s: b"export default function',"continuation"),
    ("if not web_regions_valid(paths):","if false:","bad_continuation"),
    ("if i+1==n or ops[p+5]","if i+1==n and ops[p+5]","projection_boundary"),
    ("if ops.len%3!=0: return false","if ops.len%3==0: return false","projection_boundary"),
    ("if writers.at(id)!=0 and writers.at(id)!=doc:","if true:","access_sets"),
    ("and ops[4]==23 and ops[7]==2","or ops[4]==23 and ops[7]==2","reject_similar_press"),
    ("return shells>=8","return shells>8","share"),
    ("ops[12]!=21","ops[12]==21","direct"),
    ("if c==95: c=47","if c==95: c=48","sri"),
    ("if kind==0 or (template","if kind==1 or (template","selection"),
    ("regionRows=[","regionRowz=[","rows"),
    ("s$n=v;break;","s$n=v;break","scalar"),
    ("if not changed: break","if changed: break","timer_closure"),
    ("navigation.addEventListener('navigate',regionDoor)","navigation.addEventListener('navigate',wrongDoor)","boot")
]

def rows(path):
    return list(csv.DictReader(path.read_text().splitlines(),delimiter="\t"))

def sampled(src):
    # Preserve the original sample and reject stale reports. Every live
    # mutant must have exactly one disposition, even for repeated lines.
    files={p.name:p.read_text().splitlines(keepends=True) for p in Path(".").glob("*.lsrk")}
    reports={p.stem+".lsrk":rows(p) for p in Path("oracle/mutation").glob("*.tsv")}
    assert files.keys()==reports.keys(),files.keys()^reports.keys()
    witnesses=rows(Path("oracle/refusals.tsv"))
    tested={(r["file"],r["line"]) for r in witnesses}
    assert len(tested)==len(witnesses)
    def key(r): return r["file"],r["line"],r["was"],r["became"]
    equivalent={key(r) for r in rows(Path("mutation-survivors.tsv")) if r["equivalence"].strip()}
    # Two additional equivalent survivors were sampled by the reviewer.
    remaining={("loader.lsrk","120"," or c==13","(removed)"),("loader.lsrk","96",">=",">")}
    assert remaining<=equivalent
    for file,line,old,new in remaining:
        assert old in files[file][int(line)-1]
    for file,report in reports.items():
        assert report or file=="templates.lsrk",file
        for r in report:
            assert r["file"]==file and files[file][int(r["line"])-1].strip()==r["source"],r
            assert r["result"] in ("SURVIVED","refused"),r
            if r["result"]=="SURVIVED":
                assert (key(r) in equivalent) != (key(r)[:2] in tested),r
                remaining.add(key(r))
    assert equivalent<=remaining,equivalent-remaining

    # Replay each newly covered survivor in isolation. A compiler error
    # cannot count as a kill.
    for row in witnesses:
        file=row["file"]
        faults=[f for f in reports[file] if f["line"]==row["line"] and f["result"]=="SURVIVED"]
        assert faults,row
        lines=files[file]
        index=int(row["line"])-1
        line=lines[index]
        for fault in faults:
            # The TSV has no column offset. Exercise each possible location.
            assert line.strip()==fault["source"] and fault["was"] in line,(file,index,line)
            replacement="" if fault["became"]=="(removed)" else fault["became"]
            for match in re.finditer(re.escape(fault["was"]),line):
                change=line[:match.start()]+replacement+line[match.end():]
                anchor=line
                for end in range(index+1,len(lines)):
                    if src.count(anchor)==1: break
                    anchor+=lines[end]
                    change+=lines[end]
                yield anchor,change,row["witness"]

def check(src,d,cases):
    from concurrent.futures import ThreadPoolExecutor
    import focused,mutation_inputs
    key=mutation_inputs.verify(src,d,cases)
    cache=Path("oracle/seeded.json")
    jobs=[*faults,*sampled(src)]
    if cache.exists():
        prior=json.loads(cache.read_text())
        if prior["inputs"]==key:
            assert len(prior["results"])==len(jobs)
            for result,(anchor,change,group) in zip(prior["results"],jobs):
                assert result["site"]==anchor.splitlines()[0] and result["mutation"]==change.splitlines()[0]
                assert result["witness"].startswith("test_web_regions_"+group)
            print("Validated cached witnesses",len(jobs),key,flush=True)
            return prior["results"]
    def witness(item):
        idx,(anchor,change,group)=item
        assert src.count(anchor)==1,anchor
        chosen=[case for case in cases if ('test_web_regions_'+group) in case]
        if group=="boot": chosen=chosen[:1]
        assert chosen,group
        if group=="pending_budget":
            # The test-only copies have a smaller arena. Apply the same
            # mutation there as to the unbounded production version.
            assert chosen[0].count(anchor)==2
            chosen=[chosen[0].replace(anchor,change)]
        f=d/f"mutant{idx}.lsrk"
        if any("web_regions_page_replay(" in case for case in chosen):
            chosen.insert(0,next(c for c in cases if "fn web_regions_page_replay(" in c))
        mutated=src.replace(anchor,change)
        # A comment can mention an import no selected case calls.
        code=focused.reachable(re.sub(r"^[ \t]*//.*$","",mutated,flags=re.M),chosen)
        f.write_text(code)
        killed=focused.wasm(f,code,mutant=True)
        arm="wasm32"
        if not killed:
            f.write_text(mutated+"\n"+"\n".join(chosen))
            r=sp.run([os.environ["LASER"],"test",f,"--json","--native-timeout-ms","3600000"],stdout=sp.PIPE,text=True)
            data=complete(json.loads(r.stdout),f)
            assert r.returncode==1 and not data["ok"] and data["failed"] and not data["fuel_exhausted"],(group,r.stdout[:500])
            killed=data["failures"][0]["test"]
            arm="laser test"
        result=dict(site=anchor.splitlines()[0],mutation=change.splitlines()[0],witness=killed,arm=arm)
        print("refused",idx,group,flush=True)
        return result
    workers=int(os.environ.get("REGIONS_MUTATION_JOBS","1"))
    assert 1<=workers<=2
    with ThreadPoolExecutor(max_workers=workers) as pool:
        results=list(pool.map(witness,enumerate(jobs)))
    cache.write_text(json.dumps(dict(inputs=key,results=results),indent=2)+"\n")
    return results

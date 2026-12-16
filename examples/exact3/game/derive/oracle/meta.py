from pathlib import Path
from replay import lit
import re
def meta():
    s=["pub fn test_classified() -> bool:","\tvar members: FixedArray[u32, 3]=fixed_new()"]
    add=lambda line:s.append("\t"+line)
    for idx,line in enumerate(Path("oracle/classified.txt").read_text().splitlines()):
        if line.startswith("LOOK|"):
            assert line.endswith("|1")
            add('if gdr_path(a: b"a :: Glow", b: b"b :: Glow"): return false')
            add('if not gdr_path(a: b"a :: Glow", b: b"a :: Glow"): return false')
            continue
        inp,release,definition,status=line.split("|")
        sections=re.findall(r'tracks : \[(.*?)\]',inp)
        if len(sections)==2:
            add(f'if gdr_section(name: b"tracks", seen: true, populated: {str(bool(sections[0])).lower()})!={status}: return false')
            continue
        entries=[(p.strip(),f) for p,f in re.findall(r'([a-zA-Z :]+) \((.*?)\)',sections[0])]
        assert entries
        if len(entries)>1 and entries[0][0]==entries[1][0]:
            assert status=="10"
            add(f'if not gdr_path(a: b"{entries[0][0]}", b: b"{entries[1][0]}"): return false')
            continue
        for j,(path,spec) in enumerate(entries):
            fields=definition.split("struct "+path.split()[-1],1)[1].strip()
            if path.endswith("Glow"): fields=definition.split("mod "+path[0])[1].split("struct Glow")[1].strip()
            fields=fields[1:].split("}" if fields[0]=="{" else ")")[0].split(",")
            names=[x.strip().split(":")[0].split()[-1] if ":" in x else str(k) for k,x in enumerate(fields)]
            actual=bytes(int("Track<" in x) for x in fields)
            ids=[names.index(x) for x in re.findall(r'\w+',spec)]
            for k,x in enumerate(ids): add(f"members[{k}]={x}")
            n=len(re.findall(r'\w+',spec.split(";")[0]))
            expected=status if j==len(entries)-1 else "0"
            add(f'if gdr_member(types: {lit(actual)}, members: members.as_slice().take({len(ids)}), tracked: {n})!={expected}: return false')
    add("return true")
    s+=["pub fn test_declarations() -> bool:","\tvar rows: FixedArray[GdrEntry, 6]=fixed_new()"]
    for i,(name,section,path) in enumerate([("Res",6,0),("Still",4,1),("Glow",4,2),("Glow",5,2),("Auto",1,3),("Wide",0,4)]):
        full="saved.wide" if name=="Wide" else name
        add(f'rows[{i}]=GdrEntry(path: {path}, section: {section}, short_id: gdr_id(b"{name}"), named_id: gdr_id(b"{full}"))')
    for line in Path("oracle/declarations.txt").read_text().splitlines():
        if line.startswith('A '):
            _,path,kind,code,num,facts,key,frame,name=line.split(' ')
            add(f'let a{kind}=gdr_asset(path: {lit(path.encode())}, kind: {kind}, generated: {code}, line: {num}, first: 0, count: {facts}, facts: {facts})')
            for field,value in (("handle",key),("key",frame),("line",num),("count",facts),("kind",kind),("generated",code),("code",0)):
                add(f'if a{kind}.{field}!={value}: return false')
        elif line.startswith("L "):
            _,name,idx,key=line.split()
            i=["Res","Still","Glow","duplicate","Auto","Wide"].index(name)
            add(f'let c{i}=gdr_component(rows: rows.as_slice(), at: {i})')
            add(f'if c{i}.code!=0 or c{i}.index!={idx} or c{i}.id!={key} or c{i}.engine!={int(i==4)} or c{i}.tracked!={int(i==2)}: return false')
        else:
            _,a,b,c,key=line.split()
            assert (a,b,c)==("2","2","1")
            add('var dst: FixedArray[u8, 24]=fixed_new()')
            add('let n=gdr_qualified(prefix: b"gdr-oracle", name: b"declarations", edit dst: dst.as_mut_slice())')
            add(f'if n!=24 or gdr_id(dst.as_slice())!={key}: return false')
    add('return gdr_component(rows: rows.as_slice(), at: 3).code==2')
    s.append("pub fn test_refusals() -> bool:")
    lines=Path("oracle/refusals.txt").read_text().splitlines()
    for line in lines:
        k,*v,err=line.split("|")
        if k=="H":
            name,owned=v
            code=0 if not err else 7 if "growing" in err else 11
            add(f'if gdr_head(name: b"{name}", owned: {owned})!={code}: return false')
        if k=="C":
            add(f'if gdr_commands(is_enum: {str(v[0].startswith("enum")).lower()}, generic: {str("<" in v[0]).lower()})!={str(not err).lower()}: return false')
        if k=="L":
            name=v[0].split(":")[0]
            add(f'if gdr_section(name: b"{name}", seen: true, populated: {str("[A]," in v[0]).lower()})!={8 if "expected" in err else 10 if err else 0}: return false')
        if k=="D" and "hint" in v[0]:
            clauses=re.search(r'hint\((.*?)\)',v[0])[1].split(",")
            cs=bytes(0 if "..=" in x else 1 if "step" in x else 2 if "group" in x else 3 if x=="colour" else 4 if x=="angle" else 5 for x in clauses)
            code=0 if not err else 3 if "one hint" in err else 4 if "inclusive" in err else 5
            add(f'if gdr_about(form: 1, flags: 0, unit_name: b"", hint_count: {v[0].count("hint")}, clauses: {lit(cs)}).code!={code}: return false')
    add("return true")
    return "\n".join(s)+"\n"+Path("oracle/guards.lsrk").read_text()

def replay(vec):
    tests=["pub fn test_tracks() -> bool:", "\tvar a: FixedArray[u64, 2]=fixed_new()",
           "\tif gdr_deadline(ends: a.as_slice().take(0), finite: b\"\").present!=0: return false",
           "\tif gdr_deadline(ends: a.as_slice(), finite: b\"\").present!=0: return false"]
    for i,line in enumerate(vec.splitlines()[1:]):
        a,b,x,y,t,p=map(int,line.split())
        tests.extend([f"\ta[0]={a}",f"\ta[1]={b}",f'\tlet r{i}=gdr_deadline(ends: a.as_slice(), finite: b"\\x0{x}\\x0{y}")',f"\tif r{i}.tick!={t} or r{i}.present!={p}: return false"])
    return "\n".join(tests+["\treturn true",""])

def small():
    from builds import vectors
    from ownership import ownership
    return ownership()+vectors()+meta()+replay(Path('oracle/tracks.txt').read_text())

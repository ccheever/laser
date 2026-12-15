"""Run independent seeded edits in a shared Wasm build.

Only direct calls between private implementations are cloned. Every entry
has a fresh Wasm instance and the unmodified control runs in every batch.
If a seed changes anything except a single reachable procedure, run the
original whole-program check for that seed instead.
"""
import re
from pathlib import Path
from check import build, laser, root, run

definition=re.compile(r"(?m)^(?:pub )?fn (p3_\w+)\([^\n]+\n(?:[\t][^\n]*\n|\n)*")
reference=re.compile(r"\b(p3_\w+)\b")


def procedures(code):
    found={item[1]:item[0] for item in definition.finditer(code)}
    assert len(found)==len(definition.findall(code))
    return found


def seeds(group,production,code):
    for row in (group/"oracle/mutations.tsv").read_text().splitlines():
        label,before,after=row.split("\t")
        if "@" in label:
            label,module=label.split("@")
            module,_,occurrence=module.partition(":")
            original=(group/(module+".lsrk")).read_text()
            parts=original.split(before)
            if not occurrence: assert len(parts)==2,(label,before)
            index=int(occurrence or "0")+1
            assert index<len(parts),(label,before)
            after=before.join(parts[:index])+after+before.join(parts[index:])
            before=original
        assert before!=after and production.count(before)==1 and code.count(before)==1,label
        yield label,code.replace(before,after)


def targeted(group,production,code,entry,wasm):
    base=procedures(code)
    edges={key:set(reference.findall(source)).intersection(base)-{key} for key,source in base.items()}
    refused=[]
    pending=[]
    def flush():
        if not pending: return
        lines=[code]
        names={}
        for i,(label,selected,changed) in enumerate(pending):
            rename={key:f"p3_fault_{i}_"+key[3:] for key in selected}
            for key in base:
                if key not in rename: continue
                if key==entry: lines.append("@export_abi")
                lines.append(reference.sub(lambda m:rename.get(m[1],m[1]),changed[key]))
            names[rename[entry]]=label
        (build/"mutant.lsrk").write_text("\n".join(lines))
        stack=["--wasm-ld-arg","-zstack-size=524288"] if group.name=="packs" else []
        run(laser,"build","mutant.lsrk","--lean","--target=wasm32",*stack,"--dev","-o","mutant.wasm")
        for key,label in [(entry,None),*names.items()]:
            run("node",root/"oracle/group.mjs","mutant.wasm",(group/"oracle/vectors.txt").resolve(),key,reject=label is not None)
            if label is not None:
                refused.append(label)
                print("refused",label,flush=True)
        pending.clear()
    for label,mutant in seeds(group,production,code):
        changed=procedures(mutant)
        diff={key for key in base if base[key]!=changed.get(key)}
        if len(diff)==1:
            key=next(iter(diff))
            if key in changed and code.replace(base[key],changed[key])==mutant:
                affected=diff.copy()
                while added:={k for k in base if edges[k]&affected and k not in affected}:
                    affected.update(added)
                if entry in affected:
                    need={entry}
                    while extra:=set.union(*(edges[k] for k in need))&affected-need:
                        need.update(extra)
                    pending.append((label,need,changed))
                    if len(pending)==12: flush()
                    continue
        flush()
        wasm(mutant,True)
        refused.append(label)
        print("refused",label,flush=True)
    flush()
    return refused

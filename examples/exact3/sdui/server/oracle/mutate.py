"""Compile independent mutants together. Only clone the edited function
and the callers on the path to its witness. Keep vendor sources intact."""
import re
from pathlib import Path

def functions(src):
    return {m[1]:m[0] for m in re.finditer(r"^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)+",src,re.M)}

def mutations(src,table):
    defs=functions(src)
    chunks=[]
    for i,(module,old,new,case) in enumerate(table):
        raw=Path(module+".lsrk").read_text()
        if module in ("request","parser_messages"): raw=re.sub(r"\bbase_", "ss_http_base_", raw)
        assert old in raw
        mutated=functions(raw.replace(old,new,1))
        diff=[n for n in mutated if mutated[n]!=defs[n]]
        assert len(diff)==1, (module,old,diff)
        names={}
        def clone(name):
            if name in names: return names[name]
            code=mutated.get(name,defs[name])
            # K calls form an acyclic graph.
            for callee in set(re.findall(r"\b(ss_\w+)\(",code))-{name}:
                if callee in defs:
                    repl=clone(callee)
                    code=re.sub(r"\b"+callee+r"\(",repl+"(",code)
            if code==defs[name]:
                names[name]=name
            else:
                names[name]=name+"_fault"+str(i)
                chunks.append(code.replace("fn "+name+"(","fn "+names[name]+"(",1))
            return names[name]
        witness="test_ss_"+case
        assert clone(witness)!=witness,(module,old,case)
    return "\n".join(chunks)

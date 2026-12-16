"""Slice each mutant to its callers' vectors and their transitive callees."""
import re, report

def select(source,lines,needle):
    pieces=re.split(r'(?m)(?=^(?:pub )?(?:fn|record|sum|const) )',source)
    decls={}
    for p in pieces:
        m=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',p)
        if m:
            decls[m[1]]=p.replace('@export_abi','')
    def names(s):
        return set(re.findall(r'\b\w+\b',s)) & decls.keys()
    deps={k:names(v) for k,v in decls.items()}
    roots={k for k,v in decls.items() if needle in v}
    def closure(needed):
        while True:
            more=needed.union(*(deps[k] for k in needed))
            if more==needed:return more
            needed=more
    chosen=[x for x in lines if closure(names(x)) & roots]
    assert chosen,needle
    needed=closure(names('\n'.join(chosen)))
    return '\n'.join(v for k,v in decls.items() if k in needed), chosen

def check(d,portable,regular,render,run,laser,native,hosted):
    refused=[]
    for i,line in enumerate(open("oracle/mutations.tsv")):
        key,before,after=line.rstrip('\n').split("\t")
        extra=key in native
        files=portable|native if extra else portable
        lines=hosted if extra else regular
        flags=["--target=native64"] if extra else []
        assert files[key].count(before)==1,before
        mutant=d/f"mutant{i}.lsrk"
        marked=files[key].replace(before,before+" // SEAM_MUTATE")
        src="\n".join(marked if k==key else v for k,v in files.items())+"\n"+open("oracle/native.lsrk" if extra else "oracle/tests.lsrk").read()
        from fault import probes
        for guard in (["native_guards"] if extra else ["guards","audit_guards"]):
            src+="\n"+open("oracle/"+guard+".lsrk").read()
        src+="\n"+probes(src,"lib" if extra else "encoding")[0]
        sub,cases=select(src,lines,"// SEAM_MUTATE")
        mutant.write_text(sub.replace(before+" // SEAM_MUTATE",after)+render(cases))
        j=report.tests(run(laser,"test",mutant,*flags,"--json",bad=True),mutant,mutant=True)
        assert j["failed"]>0 and len(j["arms"])==3
        refused.append([key,before,j["failed"]])
    return refused

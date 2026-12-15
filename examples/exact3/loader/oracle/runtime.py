"""Trace the first entry to each local K body during the observed Rust run."""
import os
from pathlib import Path
import re
import subprocess

PRELUDE = r"""
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

static void loader_record_entry(const char *name) {
    FILE *log = fopen(getenv("LOADER_ENTRIES"), "a");
    if (!log || fprintf(log, "%s\n", name) < 0 || fclose(log)) abort();
}
"""
DEFINITION = re.compile(r"^(?:static )?uint32_t (?:laser|launch|provider)_(loader_\w+|plan_adapter_decode|plan_semantics_lookup)\(.*?\) \{", re.M)

def instrument(directory):
    counters=slots()
    def entry(match):
        return match[0] + """
    loader_calls[%d]++;\n    static atomic_flag visited = ATOMIC_FLAG_INIT;
    if (!atomic_flag_test_and_set(&visited)) loader_record_entry("%s");""" % (counters[match[1]],match[1])
    declared = set()
    for module in ("loader", "launch", "provider"):
        code = (directory/f"{module}.c").read_text()
        declared.update(DEFINITION.findall(code))
        src = directory/f"observed_{module}.c"
        header = "extern _Thread_local uint64_t loader_calls[];\n"
        if module=="loader":
            header = f"_Thread_local uint64_t loader_calls[{len(counters)}];\n"+r"""
uint64_t loader_counter(size_t slot) { return loader_calls[slot]; }
void loader_rejected(const char *site) {
    FILE *log = fopen(getenv("LOADER_SITES"), "a");
    if (!log || fprintf(log, "%s\n", site) < 0 || fclose(log)) abort();
}
"""
            code,n=re.subn(r"^uint32_t laser_model_delivered\(.*?\) \{",lambda m:m[0]+f" loader_calls[{counters['model_delivered']}]++;",code,flags=re.M)
            assert n==1
        src.write_text(PRELUDE + header + DEFINITION.sub(entry, code))
        obj = src.with_suffix(".o")
        subprocess.run([os.environ.get("CC","clang"),"-std=c11","-O3","-ffp-contract=off",
                        "-c",src,"-o",obj],check=True)
        subprocess.run([os.environ.get("AR","ar"),"rcs",directory/f"libobserved_{module}.a",obj],check=True)
    return declared

def functions():
    local={p.name: sorted(re.findall(r"^(?:pub )?fn (loader_\w+)\(", p.read_text(), re.M))
            for p in sorted(Path(".").glob("*.lsrk"))}

    local["vendor/plan/codec/oracle/adapter/decode.lsrk"]=["plan_adapter_decode"]
    local["vendor/plan/semantics/oracle/adapter/edits.lsrk"]=["plan_semantics_lookup"]
    return local

def coverage(log):
    called = set(log.read_text().splitlines())
    return {name:dict(called=sorted(called.intersection(names)),missed=sorted(set(names)-called))
            for name,names in functions().items()}

def slots():
    names = set().union(*functions().values()) | {"model_delivered"}
    return {name:i for i,name in enumerate(sorted(names))}

def observe_sites(src=None,update=None):
    counters=slots()
    sites=[]
    for p in sorted(Path("oracle/adapter").glob("*.rs")):
        original=p.read_text()
        seen={}
        def wrap(m):
            name=m[1]
            method=re.findall(r"\bfn (\w+)",original[:m.start()])[-1]
            key=f"{p.stem}.{method}.{name}"
            seen[key]=seen.get(key,0)+1
            site=f"{key}.{seen[key]}"
            sites.append(site)
            return f'crate::observed!("{site}", {counters[name]}, {name}, '
        observed=re.sub(r'\b(loader_\w+|model_delivered|plan_adapter_decode|plan_semantics_lookup)\(',wrap,original)
        if src and observed!=original:
            file=src/p.name
            source=file.read_text()
            assert source.count(original)==1,p
            update(file,source.replace(original,observed))
    return sorted(sites)

def bypasses(log):
    expected=Path("oracle/sites.txt").read_text().splitlines()
    assert expected==observe_sites(), "adapter call sites changed"
    actual=set(log.read_text().splitlines())
    assert sorted(actual)==expected,(set(expected)-actual,actual-set(expected))
    print("Rejected adapter bypasses",len(actual))
    return sorted(actual)

if __name__=="__main__":
    print(*observe_sites(),sep="\n")

"""Generate an ABI replay object once per sweep. Each mutant links that same object."""
import json,re
from pathlib import Path

def prepare(S,run):
    code=['#include "unit.h"', '#include <string.h>', 'int main(void){uint32_t status;uint8_t ok;']
    def literal(xs):
        return "{"+",".join(str(x)+"ULL" for x in xs)+"}"
    for i,line in enumerate(Path("oracle/expanded-vectors").read_text().splitlines()):
        f,b,a,v=json.loads(line)
        code+=["{",f"uint64_t q[]={literal(b)},expected[]={literal(a)};",
               f"if(laser_{f}((LaserMutSliceU64){{q,{len(b)}}},&status)||status!={v}||memcmp(q,expected,sizeof q))return 1;","}"]
    guards=Path("oracle/expanded_guards.lsrk").read_text()
    for entry in re.findall(r"pub fn (test_\w+)\(",guards):
        code.append(f"extern uint32_t laser_{entry}(uint8_t*); if(laser_{entry}(&ok)||!ok)return 1;")
    code.append("return 0;}")
    (S/"guards").write_text(guards.replace("pub fn test_", "@export_abi\npub fn test_"))
    (S/"sweep.c").write_text("\n".join(code))
    run(["cc","-std=c11","-I",S/"abi","-c",S/"sweep.c","-o",S/"sweep.o"],"driver")

"""Run an extra copy of the native replay with per-function entry counters."""
from pathlib import Path
import re


def exercise(run, laser, directory, suite, body):
    # Instrument only this supplemental build. Cargo and the three arms
    # continue to use the compiler's unmodified output.
    abi=directory/'runtime'
    run(laser,'build',suite,'--dev','--lean','--emit-abi',abi)
    src=(abi/'suite.c').read_text()
    names=sorted(re.findall(r'^(?:pub )?fn (rg_\w+)\(',body,re.M))
    assert names and len(names)==len(set(names))
    data=['#include <stdio.h>',f'static unsigned rigid_entered[{len(names)}];']
    def mark(match):
        name=match[1]
        if name not in names:
            return match[0]
        return match[0]+f'\n    rigid_entered[{names.index(name)}]=1;'
    data.append(re.sub(r'^(?:static )?uint32_t laser_(rg_\w+)\([^\n]*\) \{',mark,src,flags=re.M))
    data.append('int main(void) { uint32_t ret=1; if (laser_rg_vectors(&ret) || ret) return 1;')
    for i,name in enumerate(names):
        data.append(f'if (!rigid_entered[{i}]) puts("{name}");')
    data.append('return 0;}')
    code=abi/'entries.c'
    code.write_text('\n'.join(data))
    run('clang','-std=c11','-O0','-ffp-contract=off',code,'-lm','-o',abi/'entries')
    missed=run(abi/'entries').splitlines()
    assert not missed,('unexercised K functions',missed)
    return {'functions':len(names),'missed':missed}

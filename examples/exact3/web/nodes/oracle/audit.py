"""Replay the same tests against a single optimized, Lean-checked mutation."""
from pathlib import Path
import re
import os
import subprocess
import shutil

def audit(src,tests,work):
    work=Path(work)
    path=work/'mutation.lsrk'
    test_src=tests.replace('test_web_nodes_', 'web_nodes_case_')
    names=re.findall(r'pub fn (web_nodes_case_\w+)\(\) -> u32:',test_src)
    assert len(names)==tests.count('pub fn test_')>0
    main='\n@export_abi\npub fn web_nodes_audit_all() -> u32:\n'
    main+=''.join(f'\tif {name}()!=0: return {i}\n' for i,name in enumerate(names,1))
    path.write_text(src+'\n'+test_src+main+'\treturn 0\n')
    lib=work/'libmutation.a'
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--static-lib',lib,'--emit-abi',work],
                   check=True,stdout=subprocess.DEVNULL)
    entry=work/'driver.c'
    entry.write_text("""#include <stdint.h>
#include <stdio.h>
extern uint32_t laser_web_nodes_audit_all(uint32_t*);
int main(void) {
    uint32_t result = 0;
    uint32_t trap = laser_web_nodes_audit_all(&result);
    printf("%u %u\\n",trap,result);
    return 0;
}
""")
    subprocess.run(['cc','-O3','-ffp-contract=off',entry,lib,'-o',work/'driver'],check=True)
    trap,case=map(int,subprocess.check_output([work/'driver']).split())
    if trap: return 'trap '+str(trap)
    if case: return names[case-1]
    return ''

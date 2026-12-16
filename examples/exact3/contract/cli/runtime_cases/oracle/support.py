"""Log the actual test support inputs at the start of each operation."""
from pathlib import Path
import re

def instrument(rust,work):
    src=rust/'contract/cli/tests/support'
    runner=(src/'core_runner.rs').read_text()
    kernel=(src/'test_kernel.rs').read_text()
    def before(text,fn,code):
        m=re.search(r'\bfn '+fn+r'\([^{}]+?\{\n',text,re.S)
        assert m,fn
        return text[:m.end()]+code+'\n'+text[m.end():]
    runner=before(runner,'from_plan_viewport',r'''
        println!("boot\t{}\t{}\t{}\t{}\t{}",session,viewport.width.to_bits(),
            viewport.height.to_bits(),viewport.font.to_bits(),
            plan.encode().iter().map(|b|format!("{b:02x}")).collect::<String>());''')
    for fn,arg in [('boot_internal','url'),('derive','name'),('slot','name'),('act','name')]:
        runner=before(runner,fn,'println!("action\\t'+fn+'\\t{}",crate::hex('+arg+'));')
    runner=before(runner,'dispatch',r'println!("event\t{}\t{}",view,crate::hex(&format!("{event:?}")));')
    kernel=before(kernel,'node_by_key',r'println!("node\t{}",id);')
    for fn in ['find_by_test_id','find_first_by_test_id']:
        kernel=before(kernel,fn,r'println!("lookup\t{}",crate::hex(test_id));')
    (work/'test_kernel.rs').write_text(kernel)
    (work/'core_runner.rs').write_text(runner)
    return work/'core_runner.rs'

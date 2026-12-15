from pathlib import Path
from workspace import work,tree
from fuzz import compile_args
import json,subprocess

def oracle():
    log=(work/'cargo.jsonl').read_text()
    args=compile_args(log)
    args=args[:args.index('-Lnative='+str(work))]
    for line in log.splitlines():
        entry=json.loads(line)
        for name in entry.get("filenames",[]):
            if name.endswith((".dylib",".so")):args.append('-Ldependency='+str(Path(name).parent))
        if entry.get("target",{}).get('name')=='serde':
            for path in entry.get('filenames',[]):
                if path.endswith('.rlib'): serde=path
    source=(tree/'session/ios/src/pool.rs').read_text()
    row=source[source.index('#[derive(Clone, PartialEq, Eq, Serialize'):source.index('impl Row {')]
    (work/'rows.rs').write_text(row+Path('oracle/registry.rs').read_text())
    args[3]=work/'rows.rs'
    subprocess.run(args+['--extern','serde='+serde,'-o',work/'rows'],check=True)
    return subprocess.check_output([work/'rows'],text=True)
if __name__=='__main__': print(oracle(),end='')

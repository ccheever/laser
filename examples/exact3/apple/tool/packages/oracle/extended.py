"""Additional host checks on the archive and overlay installed by check.sh."""
import hashlib
import json
import os
import re
import sys
from pathlib import Path
import integration as i

# Test cases in the shared tool have permission to signal their own
# children. This lane cannot run the one case which also signals PID 1.
suite = {
    'tool': ['--lib','--','--test-threads=1','--skip',
             'terminating_an_exited_process_is_done_and_a_refused_signal_is_not'],
    'device': ['--test','native_input_links','--','--ignored','--test-threads=1'],
}
source=re.sub(r"^from .*$","", "\n".join(Path(p).read_text() for p in
    Path("order").read_text().splitlines()),flags=re.M)
assert (i.work/'packages.lsrk').read_text()==source
assert (i.src/'packages.rs').read_bytes()==(i.work/'abi/packages.rs').read_bytes()
import linked
assert (i.work/'linked/packages.lsrk').read_text()==linked.graph(i.work)[0]
built=json.loads(Path('evidence.json').read_text())
assert built['source_sha256']==hashlib.sha256(source.encode()).hexdigest()
assert built['linked']['source_sha256']==hashlib.sha256((i.work/'linked/packages.lsrk').read_bytes()).hexdigest()
assert built['compiler_pin'][:12] in (i.work/'abi/packages.rs').read_text().splitlines()[0]
for case in sys.argv[1:]:
    if case=='device': os.environ['EXACT_APPLE_CATALOGUE_CACHE']=str(i.work/'home/catalogue')
    if case=="appkit":
        report=i.launch(i.cargo+['exact-macos','--test','ibex','--','--ignored','--test-threads=1',
                        'local_packages_deliver_', 'embedded_framework_drives_and_retires_a_pdf_view',
                        'cold_protocol_link_reaches_the_routed_provider'],case)
    elif case=="device-direct":
        # Cargo adjusts the dynamic loader environment of a test executable.
        # Use the same binary and the publisher's original environment.
        output=(i.work/'device.log').read_text()
        binary=re.search(r'Running tests/native_input_links.rs \(([^)]+)\)',output).group(1)
        os.environ["EXACT_APPLE_CATALOGUE_CACHE"]=str(i.work/'home/catalogue')
        report=i.launch([binary,'--ignored','--test-threads=1'],case)
        report["command"]=report["command"].replace(binary,'$NATIVE_INPUT_LINKS_BINARY')
    else:
        report=i.launch(i.cargo+['exact-apple-tool',*suite[case]],case)
    report['source_sha256']=hashlib.sha256(source.encode()).hexdigest()
    report['compiler_pin']=built['compiler_pin']
    report['rust_pin']=os.environ['EXACT3_PIN']
    path=Path(case+'-evidence.json')
    path.write_text(json.dumps(report,indent=2).replace(str(i.work),'$WORK')+'\n')
    if report['exit']: raise SystemExit(1)

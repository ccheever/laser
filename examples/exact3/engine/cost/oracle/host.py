from pathlib import Path
import os,re,subprocess
s=Path(os.environ['EC_DIR'])
r=Path(os.environ['RUST_TREE'])/'engine/cost/src'
for name in ['counter','resident']:
    body=(r/f'{name}.rs').read_text()
    if name=='counter':
        # Select the shimmed process interface in this isolated example only.
        # Do not change cfg in either Cargo workspace.
        assert body.count('target_os = "macos"') == 2
        body=body.replace('target_os = "macos"','ec_mock_counter')
    (s/f'{name}.inc').write_text(body.replace('//!','//'))
layouts=re.search(r'for \(size, align\) in (\[.*?\])',body)[1]
(s/'layouts.inc').write_text('&'+layouts[:-1]+',(16,16),(17,1),(1,128),(65536,1),(32768,1)]')
(s/'host.rs').write_bytes(Path('oracle/host.rs').read_bytes())
subprocess.run(['rustc','--edition=2021','--cfg','ec_mock_counter','-O','-Awarnings',s/'host.rs','-o',s/'host'],check=True)
subprocess.run([s/'host'],check=True)

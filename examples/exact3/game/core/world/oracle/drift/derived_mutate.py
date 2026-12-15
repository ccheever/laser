"""Only allow mismatches in the derived column or the published values."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).parent
edits = {
    'distance': ('let sq=x*x+y*y', 'let sq=x*x+x*x'),
    'mover_skipped': ('if not all_rows and f32_from_bits', 'if not all_rows and i>=70: continue\n\t\tif not all_rows and f32_from_bits'),
    'checkpoint_cache': ('reach[150*origin+i]', 'reach[150*target+i]'),
    'refresh': ('root:, all_rows: false, edit reach:)', 'root:, all_rows: true, edit reach:)'),
    'load_rebuild': ('root: 4, all_rows: true, edit reach:', 'root: 4, all_rows: false, edit reach:'),
    'axis': ('let y=f32_from_bits(data[at+1])\n\t\tlet sq', 'let y=f32_from_bits(data[at+2])\n\t\tlet sq'),
}
publish = {
    'serial': ('s.serial=s.serial+1', 's.serial=s.serial+2', 10),
    'reset': ('s.breaks=breaks', 's.emptied=s.serial\n\ts.breaks=breaks', 11),
    'length': ('s.breaks=breaks', 's.live=1\n\ts.breaks=breaks', 12),
    'breaks': ('count: store[4]', 'count: store[4]-1', 13),
    'order': ('store[b]=index', 'store[b]=generation', 14),
    'generation': ('store[b+1]=generation', 'store[b+1]=generation+1', 15),
}
for entry, observer, choices in [('drift_driver', 'wasm', edits), ('published_driver', 'published', publish)]:
    source = Path(entry+'.lsrk').read_text()
    for name, (old, new, *expected) in choices.items():
        assert source.count(old) == 1, (name,old)
        Path('derived_fault.lsrk').write_text(source.replace(old, new))
        with Path('derived-'+name+'.log').open('w') as stream:
            subprocess.run([os.environ['LASER'], 'build', 'derived_fault.lsrk', '--lean', '--release',
                            '--target=wasm32', '-o', 'derived_fault.wasm'], check=True, stdout=stream, stderr=subprocess.STDOUT)
            output = subprocess.check_output(['node', here/(observer+'.mjs'), 'derived_fault.wasm'], text=True, stderr=stream)
            stream.write(output)
            code = int(output.split()[-1])
            if expected:
                assert code == expected[0], (name,code)
            else:
                assert 57984 < code <= 65184 and not 60000 <= code <= 60021 and (code-1)%4 == 0, (name,code)
        print('rejected',name,flush=True)

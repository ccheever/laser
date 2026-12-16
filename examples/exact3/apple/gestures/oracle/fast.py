"""Quick Wasm refusal on just the relevant recorded cases."""
import os,re,shutil,subprocess,sys,tempfile
from pathlib import Path
from test import test

groups={
    'store':'event_rows|storage|bounded_commit_bytes|visit_storage|provider_loans|carry|queue',
    'bridge':'clock|state|scroll|style|idle',
    'queues':'queue|carry|reserve|exact_queue_grants|short_headers',
    'snapshot':'port|partial_row|viewport_query|zero_status_publishes|row_y|request_identity',
    'reorder':'reorder_requests|height_boundary|projection_loans',
    'payload':'pack|cue_transfer|transfer_tags',
}
def fast(name):
    root=Path(os.environ['GESTURE_OUT'])
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        d=Path(tmp)
        shutil.copyfile(root/'types.lsrk',d/'types.lsrk')
        src=test(d/'quick.lsrk')
        prefix,*cases=src.read_text().split('@export_abi\npub fn test_gesture_')
        subset=[part for part in cases if re.match(groups[name],part)]
        # The queue replay helper precedes the generated traces.
        common=Path('oracle/queue.lsrk').read_text()
        source=prefix+common+''.join('@export_abi\npub fn test_gesture_'+part.replace(common,'') for part in subset)
        assert subset
        src.write_text(source)
        wasm=d/'quick.wasm'
        subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','-o',wasm,'--json'],check=True,stdout=subprocess.DEVNULL)
        subprocess.run(['node','oracle/wasm.mjs',wasm],check=True)

if __name__=='__main__': fast(sys.argv[1])

"""Run all web targets after installing the bridge, preserving nonzero results."""
from stage import adapter, suite, work
import json,os,sys
env=dict(os.environ,TX_LIB=str(work),RUSTC_WRAPPER=str(adapter/'wrapper.py'),
    CARGO_PROFILE_TEST_DEBUG="0",RUST_TEST_THREADS="2",
    NODE_OPTIONS='--require="'+str(adapter/'tempdir.cjs')+'"',
    RUSTDOCFLAGS=f"-L dependency={work} --extern transaction_k={work}/libtransaction_k.rlib")
result=suite('whole',['-p','exact-static-web'],env)
(work/'whole.json').write_text(json.dumps(result))
sys.exit(result['code'])

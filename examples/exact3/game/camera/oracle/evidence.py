"""Summarize only after every comparator and test command succeeded."""
import hashlib, json, os, platform, re, subprocess
from pathlib import Path

w=Path(os.environ['TMPDIR'])
def verify(target):
    x=json.loads((w/(target+'.json')).read_text())
    assert x['ok'] and x['lean_certify_ok'] and x['verification_mode']=='lean4'
    n=x['lean_approved_sites']
    return dict(approved=n,residual=x['lean_total_sites']-n)

def counts(name):
    log=(w/(name+".log")).read_text()
    passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
    assert passed and "FAILED" not in log
    return passed

tests=int(re.search(r'(\d+)/\1 passed',(w/'tests.log').read_text())[1])
digest=(w/'k.digest').read_text().strip()
assert digest=='0x'+(w/'results').read_text().split()[-1]
faults=(w/'faults.txt').read_text().splitlines()
traces=json.loads((w/'traces.json').read_text())
rect=len((w/'rect.tsv').read_text().splitlines())
rig=sum(bool(l) for l in (w/'rigs.tsv').read_text().splitlines())
wasm=int((w/"wasm.rows").read_text().split()[1])
assert wasm==rect+rig
wasm_lines=(w/'wasm.rows').read_text().splitlines()
wasm_texts=int(wasm_lines[1].split()[0])
texts=sum(len((w/name).read_text().splitlines()) for name in ['rect.errors','rigs.errors','text.tsv'])
assert wasm_texts==texts
assert int(wasm_lines[2].split()[0])==len((w/'results').read_text().splitlines())
pin=os.environ['LASER_PIN']
from bypass import PROBES
bypass=json.loads((w/'bypass.json').read_text())
assert bypass==list(PROBES)
generated,rect_errors,look_errors=map(int,(w/'generated.log').read_text().split())
assert generated>=1_000_000 and 0<rect_errors<generated and 0<look_errors<generated
text_inputs,text_differ=map(int,(w/'text.log').read_text().split())
assert text_inputs>=1_000_000 and text_differ==0
fuzz_scenarios,fuzz_lines,fuzz_panics=map(int,(w/'fuzz.log').read_text().split())
assert fuzz_scenarios>=20000 and fuzz_panics>0
depth=[line.split()[0] for line in (w/'depth.log').read_text().splitlines()]
assert depth==['1024','2048','4096','8192'],depth
leak_runs=(w/'alloc.log').read_text().split()
assert len(leak_runs)==4,leak_runs
typed_refusals=int((w/'typed-refusals.log').read_text())
errors=sum(len((w/(name+'.errors')).read_text().splitlines()) for name in ['rect','rigs'])
data=dict(compiler=pin,rust=os.environ['EXACT3_PIN'],host=platform.platform(),
    compiler_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    k_sha256=hashlib.sha256((w/'camera.lsrk').read_bytes()).hexdigest(),
    rung1=dict(command='bash join.sh; laser verify --lean --target=TARGET --json; laser build --lean --release (native static library and wasm32)',
        native64=verify('native64'),wasm32=verify('wasm32')),
    rung2=dict(command='cargo build --offline --locked -p exact-game-camera -p exact-game-render-core; python3 oracle/record.py; cmp; laser test; node oracle/wasm.mjs; python3 oracle/faults.py',
        safe_rect=rect,rig_calls=rig,tests=tests,builds=['Native -O3','ASan/UBSan','Pilot'],
        wasm_rows=wasm,wasm_texts=wasm_texts,mutants_refused=len(faults),faults=faults,
        examples='cargo run --offline --locked -p exact-game-camera --example camera_digest; native printer cmp; wasm camera_digest()',
        digest=digest,native_and_wasm_prefixes=len((w/'results').read_text().splitlines()),three_arm_prefixes=(w/'tests.lsrk').read_text().count('pub fn test_cam_digest_'),
        observer='python3 oracle/observe.py; cmp traces.json',
        observed_cases=sum(map(len,traces.values())),
        trace_bytes=sum(n for cases in traces.values() for n,_ in cases.values())),
    rung3=dict(command='bash oracle/integrate.sh; cargo test --offline --locked --no-fail-fast -p exact-game-PACKAGE',
        camera=counts('camera'),session=counts('session'),
        typed_command='rustc --test --cfg exact_camera_delivery_refusals; run refusal::tests:: frame::tests::',
        generated_command='rustc -O oracle/generated.rs with the pinned camera and adapter rlibs',
        safe_rect_inputs=generated,safe_rect_refusals=rect_errors,
        look_rotation_inputs=generated,look_rotation_refusals=look_errors,
        exact_panic_messages=errors,typed_refusals_compared=typed_refusals,
        text_command='rustc -O oracle/text.rs; K refusal text against format! for five templates',
        text_inputs=text_inputs,
        fuzz_command='rustc -O -Cdebug-assertions=on oracle/fuzz.rs against stock and adapter; equal transcripts',
        depth_command='rustc oracle/depth.rs (opt-level 1 and -O) against stock and adapter; 8 MiB thread',
        nested_interruptions_equal=list(map(int,depth)),
        alloc_command='rustc -O oracle/alloc.rs; live heap growth over 10,000 caught refusals of three kinds',
        caught_refusals_keep_nothing=leak_runs,
        fuzz_scenarios=fuzz_scenarios,fuzz_transcript_lines=fuzz_lines,fuzz_panics=fuzz_panics,text_templates_per_input=5,typed=counts('typed'),unit=counts('unit'),skip_entrypoints=bypass,skips_refused=len(bypass)))
(w/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')

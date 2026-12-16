"""Cross-link the same generated, fixed-width C into the example. No installs."""
import os,json
from pathlib import Path

def wasm_example(s,r,dest,run,ev):
    target='wasm32-unknown-unknown'
    out=s/'cross'
    out.mkdir(exist_ok=True)
    run('clang','-O3','-ffp-contract=off','-std=c11','--target='+target,'-ffreestanding','-DLASER_FREESTANDING',
        '-c',s/'abi/sc.c','-o',out/'sc.o')
    run('llvm-ar','rcs',out/'libsc.a',out/'sc.o')
    run('rustc','--target',target,'--edition=2021','--crate-type=rlib','--crate-name=scenario_k',
        s/'abi/sc.rs','-L',out,'-lstatic=sc','-o',out/'libscenario_k.rlib',cwd=dest)
    env=dict(os.environ,CARGO_TARGET_DIR=str(s/'integrated-target'),CARGO_PROFILE_DEV_DEBUG='0',
             CARGO_ENCODED_RUSTFLAGS='\x1f'.join([f'-Ldependency={out}','--extern',f'scenario_k={out}/libscenario_k.rlib']))
    result=run('cargo','build','--offline','--locked','--target',target,'-p','exact-game-scenario',
               '--example','scenario_drive_wasm','--message-format=json-render-diagnostics',cwd=dest,env=env)
    messages=[json.loads(line) for line in result.splitlines() if line.startswith('{')]
    module,=[name for msg in messages if msg.get('target',{}).get('name')=='scenario_drive_wasm'
             for name in msg['filenames'] if name.endswith('.wasm')]
    # Bun is below the repository pin. Keep every assertion in the original
    # JS check and supply the built artifact directly to Node.
    test=(r/'tests/wasm_drive.mjs').read_text()
    check=test[test.index('async function check()'):test.index('await build();')]
    rounds=test[test.index('const DRIVES ='):test.index('async function build()')]
    assert 'return { first, last };' in check
    check=check.replace('return { first, last };',
        'return { first, last, used: e.scenario_used?.(), pins: ran.pins.map(String), reason: refused.refusal };')
    (out/'repeat.mjs').write_text("""import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const wasm=process.argv[2]
"""+rounds+check+"console.log(JSON.stringify({pairs:DRIVES,...await check()}))\n")
    ev['wasm_example']=json.loads(run('node',out/'repeat.mjs',module))
    print('wasm32 example',ev['wasm_example'],flush=True)
    # Retain the stock run above. Rebuild a second copy with the example's
    # game increment and byte stream supplied by K as well.
    example=dest/'examples/scenario_drive_wasm.rs'
    stock=example.read_text()
    code=stock.replace('w.resource_mut::<Count>().0 += 1;',
        'let value=&mut w.resource_mut::<Count>().0; *value=scenario_k::sc_counter(*value).unwrap();')
    code=code.replace("Count(0)","Count(scenario_k::sc_count_init().unwrap())")
    code=code.replace("encoded().len() as u32","scenario_k::sc_example(&mut []).unwrap()")
    code=code.replace("u32::from(encoded()[at as usize])",
        "let byte=scenario_k::sc_example_byte(at).unwrap(); assert!(byte<=255); byte")
    calls={
        'sc_counter':('scenario_k::sc_counter(*value).unwrap()','*value+1'),
        'sc_count_init':('scenario_k::sc_count_init().unwrap()','0'),
        'sc_example':('scenario_k::sc_example(&mut []).unwrap()','encoded().len() as u32'),
        'sc_example_byte':('scenario_k::sc_example_byte(at).unwrap()','u32::from(encoded()[at as usize])'),
    }
    import re
    assert set(re.findall(r'scenario_k::(sc_\w+)\(',code))==set(calls)
    code+="""
static USED:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
fn used<T>(bit:u32,value:T)->T{
    USED.fetch_or(bit,std::sync::atomic::Ordering::Relaxed);
    value
}
#[no_mangle]
pub extern "C" fn scenario_used()->u32{USED.load(std::sync::atomic::Ordering::Relaxed)}
"""
    for i,(call,_) in enumerate(calls.values()):
        assert code.count(call)==1
        code=code.replace(call,f'used({1<<i},{call})')
    def execute(body):
        example.write_text(body)
        run('cargo','build','--offline','--locked','--target',target,'-p','exact-game-scenario',
            '--example','scenario_drive_wasm',cwd=dest,env=env)
        return json.loads(run('node',out/'repeat.mjs',module))
    try:
        active=execute(code)
        ev['wasm_counter']=active
        print('wasm32 K counter',active,flush=True)
        full=(1<<len(calls))-1
        assert active['used']==full
        refused=[]
        for i,(name,(call,stock_expr)) in enumerate(calls.items()):
            # Call K, discard its answer, and use the original Rust expression.
            # All ordinary assertions still have to pass for this seed.
            bit=1<<i
            seeded=execute(code.replace(f'used({bit},{call})','{let _='+call+'; '+stock_expr+'}'))
            for key in ['pins','reason']:
                assert seeded[key]==active[key]==ev['wasm_example'][key],key
            assert seeded['used']==full-bit,(name,seeded)
            refused.append(name)
        ev['skip_k']['wasm_stock_replacements']=refused
        call=calls['sc_counter'][0]
        skipped=execute(code.replace(call,'*value'))
        assert skipped['pins']!=ev['wasm_example']['pins'],'counter bypass survived'
        ev['skip_k']['wasm_counter_mismatch']=True
    finally:
        example.write_text(stock)
    # Run the upstream leak and unchecked-reservation seeds only on the
    # private Rust overlay. The source's own finally block restores it.
    seeds=out/'seeds.mjs'
    hook=Path('oracle/adapter/seeds.mjs').read_text()
    seeds.write_text(hook+rounds+test[test.index('async function check()'):])
    original=(dest/'src/wasm.rs').read_bytes()
    assert dest.resolve().is_relative_to(s.resolve())
    output=run('node',seeds,'--seeds',cwd=dest,env=env)
    assert (dest/'src/wasm.rs').read_bytes()==original
    ev['wasm_seeds']=[x for x in output.splitlines() if x.startswith('PASS seed ')]
    assert len(ev['wasm_seeds'])==2
    print(*ev['wasm_seeds'],sep='\n',flush=True)

"""Harvest real Camp transitions without changing the registered test case."""
import json
import re
import os
from pathlib import Path
import subprocess

root = Path(os.environ["SCHEMA_DIR"])
work = Path.cwd()
game = Path(os.environ["RUST_TREE"])/"game"

def observe():
    artifacts = [json.loads(line) for line in Path("cargo.log").read_text().splitlines()
                 if line.startswith("{")]
    libs = [Path(f) for a in artifacts for f in a.get("filenames", [])]
    core = next(p for p in libs if p.name == "libexact_game_core.rlib")
    source = (game/"core/tests/data.rs").read_text()+"\n"+(root/"oracle/camp_trace.rs").read_text()
    Path("trace.rs").write_text(source)
    args = ["rustc", "--edition=2021", "-Aunused", "--extern", f"exact_game_core={core}"]
    args.extend("-Ldependency="+str(p) for p in {p.parent for p in libs})
    args.extend(["-Lnative="+str(work),"-lstatic=history",work/"trace.rs", "-o", work/"trace"])
    subprocess.run(args, cwd=game, check=True, env=dict(os.environ,SCHEMA_ABI=str(work/"history_abi/history.rs"),CARGO_PKG_NAME="schema-oracle"))
    result = subprocess.check_output(["./trace"], text=True)
    Path("trace.txt").write_text(result)
    return result

def program():
    from audit import focus
    body = (root/'oracle/camp_history.lsrk').read_text()
    library = Path('schema.lsrk').read_text()
    # Limit the private join to the reachable data operations.
    body = body.replace('@export_abi\n','')
    entries = {'gc_schema_camp_same','gc_schema_camp_event'}
    result, _ = focus(library+body,body,entries)
    return result


def generate(trace):
    from replay import literal, pairs
    ops = ['start','step','retain','load','restore','open','forkstep']
    code = ['pub fn test_gc_schema_camp_history() -> bool:', '\tvar bank: FixedArray[u32, 48]=fixed_new()']
    for i, line in enumerate(trace.splitlines()):
        cmd,steps,tick,confirmed,original,*samples=line.split()
        op=ops.index(cmd)
        code += [
            f'\tlet s{i}=gc_schema_camp_event(edit bank: bank.as_mut_slice(), op: {op}, arg: {steps})',
            f'\tif s{i}>=4: return false',
            f'\tif bank[s{i}*12+3]!={tick} or bank[s{i}*12+1]!={confirmed}: return false',
            f'\tif (bank[s{i}*12]==1)!={original}: return false']
        for row,data in pairs([700,0,1,698,699],samples):
            code.append(f'\tif not gc_schema_camp_same(bank: bank.as_slice(), slot: s{i}, row: {row}, want: {literal(data)}): return false')
            if i == 0 and row == 700:
                for pos in (0, -1):
                    changed = bytearray.fromhex(data)
                    changed[pos] ^= 1
                    code.append(f'\tif gc_schema_camp_same(bank: bank.as_slice(), slot: s{i}, row: {row}, want: {literal(changed.hex())}): return false')
    return '\n'.join(code+['\treturn true',''])



def mutations(laser, replay):
    changes = [
        ('bytes[i]!=want[i]', 'false'),
        ('src: b"pack "', 'src: b"pack!"'),
        ('row%2==0', 'row%2!=0'),
        ('bank[b+1]=bank[b+3]', 'bank[b+1]=0'),
        ('bank[b]=lifetime', 'bank[b]=1'),
        ('bank[a+4+n+i]=n+i', 'bank[a+4+n+i]=n+i+1'),
        ('src: 1, dst: 0', 'src: 0, dst: 0'),
        ('if row==700: count+=n', 'if row!=700: count+=n'),
    ]
    first = replay.index('fn gc_schema_camp_move(')
    body = replay[first:]
    code = replay[:first]
    tests = set()
    for i, (old, new) in enumerate(changes):
        assert body.count(old) == 1
        prefix = f'gc_schema_camp{i}_'
        code += '\n'+body.replace(old, new).replace('gc_schema_camp_', prefix)
        tests.add('test_'+prefix+'history')
    Path('camp_mutations.lsrk').write_text(code)
    run = subprocess.run([laser, 'test', 'camp_mutations.lsrk', '--target=native64'],
                         text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    Path('camp_mutations.log').write_text(run.stdout)
    assert run.returncode and '3-arm parity test' in run.stdout, run.stdout[-1200:]
    assert set(re.findall(r"FAIL (test_gc_\w+):", run.stdout)) == tests
    for name in tests:
        assert f"FAIL {name}: pilot=Ok(0) arm1=`{name} 0 0` arm2=`{name} 0 0`" in run.stdout
    return len(tests)

def check_history():
    from audit import scan
    laser = os.environ['LASER']
    text = program()
    Path("history.lsrk").write_text(text.replace("fn gc_schema_camp_event(", "@export_abi\npub fn gc_schema_camp_event(")
                                     .replace("pub fn gc_schema_camp_encode(", "@export_abi\npub fn gc_schema_camp_encode("))
    subprocess.run([laser,"build","history.lsrk","--lean","--release","--target=native64",
                    "--emit-abi","history_abi","--static-lib","libhistory.a"],check=True)
    trace = observe()
    assert trace == (root/"oracle/trace.txt").read_text()
    replay = text+generate(trace)
    scan(replay)
    Path('camp_test.lsrk').write_text(replay)
    native = subprocess.check_output([laser,"test","camp_test.lsrk","--target=native64"], text=True,stderr=subprocess.STDOUT)
    print(native)
    result = re.search(r"(\d+)/(\d+) passed",native)
    assert result and result[1]==result[2] and int(result[1])==replay.count('pub fn test_gc_')>0
    portable = work/'camp_wasm'
    portable.mkdir(exist_ok=True)
    (portable/'camp.lsrk').write_text(replay.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_'))
    subprocess.run([laser,"build","camp.lsrk","--lean","--release","--target=wasm32","-o","replay.wasm"],
                   check=True,cwd=portable)
    wasm = subprocess.check_output(["node",root/"oracle/wasm.mjs",result[1]],text=True,cwd=portable)
    print(wasm)
    count = int(re.search(r"Wasm replay passed (\d+)",wasm)[1])
    return dict(mutations_refused=mutations(laser, replay), transitions=len(trace.splitlines()), three_arm=int(result[1]), wasm=count,
                pack_comparisons=700*len(trace.splitlines()),resource_comparisons=len(trace.splitlines()))


if __name__ == '__main__':
    print(check_history())

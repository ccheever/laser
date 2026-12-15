import json,os,pathlib,platform,re
S=pathlib.Path(os.environ['S'])
read=lambda name:(S/name).read_text()
approved,sites=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',read('build.log')).groups())
tests=int(re.search(r'(\d+)/(\d+) passed',read('replay.log'))[1])
report=dict(compiler_pin=(pathlib.Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
 rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',host=platform.platform(),
 rungs={
 '1':dict(commands=['laser verify ce.lsrk --target=native64 --lean','laser build ce.lsrk --target=native64 --release --lean --emit-abi out --static-lib out/libce.a','laser build ce.lsrk --target=wasm32 --release --lean -o ce.wasm','node oracle/wasm.js ce.wasm'],approved=approved,residual=sites-approved,wasm=read('wasm.log').splitlines()[0],wasm_tests=len(read('wasm-tests.log').splitlines())),
 '2':dict(commands=['source oracle/collect.sh','cargo test --offline --locked --tests','source oracle/run.sh','python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps link fmt-*','laser test replay.lsrk --target=native64','python3 -u oracle/mutate.py'],rust_tests=sum(map(int,re.findall(r'test result: ok. (\d+) passed',read('rust-tests.log')))),vectors=json.loads(read('replayed.json')),three_arm_tests=tests,mutations=read('fault.log').count('refused ')),
 '3':dict(commands=['source oracle/adapter/run.sh','cargo test --workspace --offline --locked -- --test-threads=1'],tests=dict(zip(['core-data','inline','format_locales','record','untrusted'],map(int,re.findall(r'test result: ok. (\d+) passed',read('adapter.log'))))))})
pathlib.Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

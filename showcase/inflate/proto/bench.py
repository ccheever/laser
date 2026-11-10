"""Candidate arm in the frozen gateway native harness. Never time heldout.

Builds/scratch live in _src/a1; pinned libraries and corpus in _src/a0b are read
only. Two seven-round parity sessions preserve the incumbent timing protocol.
"""
import datetime
import hashlib
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys
from collections import defaultdict
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent/'_src/a0b'
BUILD = ROOT.parent/'_src/a1/build'
REC = HERE/'recorded'
HARNESS = HERE.parent/'gateway-bench'

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def command(args):
    return subprocess.check_output(list(map(str,args)),text=True,env={**os.environ,'TMPDIR':str(BUILD),'PYTHONDONTWRITEBYTECODE':'1'})

def build():
    BUILD.mkdir(parents=True,exist_ok=True)
    flags = ['clang','-O3','-g','-mcpu=native','-fno-builtin','-fno-lto','-fno-stack-protector']
    sources = [HARNESS/'native.c',HERE/'inflate_msg.c']
    commands = []
    for arm,extra in [('proto',[]),('proto-novec',['-fno-vectorize','-fno-slp-vectorize'])]:
        cmd = flags+extra+['-DGATEWAY_PROTO']+sources+['-o',BUILD/(arm+'-bench')]
        command(cmd); commands.append(list(map(str,cmd)))
        cmd = flags+extra+['-shared',HERE/'inflate_msg.c','-o',BUILD/(arm+'.dylib')]
        command(cmd); commands.append(list(map(str,cmd)))
    for name,extra in [('ng',['-DZNG','-I'+str(EXT/'build/zlib-ng'),EXT/'build/zlib-ng/libz-ng.a']),('system',['-lz'])]:
        cmd = flags+['-shared',HERE/'oracle.c']+extra+['-o',BUILD/f'oracle-{name}.dylib']
        command(cmd); commands.append(list(map(str,cmd)))
    # Verify the exact incumbent images; no rebuild or write in the frozen lane.
    old = json.loads((HARNESS/'recorded/build.json').read_text())
    for name in ['zlib-ng-bench','system-zlib-bench']:
        assert sha(EXT/'build'/name) == old['sha256']['build/'+name]
    receipt = {'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'commands':commands,
      'compiler':command(['clang','--version']),'source_sha256':{str(p.relative_to(ROOT)):sha(p) for p in sources+[HERE/'inflate_msg.h',HERE/'fixed_tables.h']},
      'binary_sha256':{str(p):sha(p) for p in [BUILD/'proto-bench',BUILD/'proto-novec-bench',BUILD/'proto.dylib',BUILD/'proto-novec.dylib',EXT/'build/zlib-ng-bench',EXT/'build/system-zlib-bench']},
      'zlib_ng_pin':'425439062b114a0f6cf625022c41d929c7e879f9'}
    (REC/'build.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print('Built vectorized and vectorization-off candidate; pinned stock images verified')

def run(session,rounds=7):
    destination = REC/session
    if destination.exists():
        raise RuntimeError('Refusing to overwrite session')
    manifest_bytes = (HARNESS/'recorded/corpus.jsonl').read_bytes()
    freeze = json.loads((HARNESS/'recorded/freeze.json').read_text())
    assert hashlib.sha256(manifest_bytes).hexdigest() == freeze['manifest_sha256']
    all_rows = [json.loads(l) for l in manifest_bytes.splitlines()]
    rows = [r for r in all_rows if r['split'] == 'parity']
    for row in rows:
        for key in ['wire','plain']:
            assert sha(EXT/row[key]) == row[key+'_sha256']
    receipt = json.loads((REC/'build.json').read_text())
    for path,digest in receipt['binary_sha256'].items():
        assert sha(Path(path)) == digest
    for path,digest in receipt['source_sha256'].items():
        assert sha(ROOT/path) == digest
    env = {'session':session,'split':'parity','rounds':rounds,
      'start_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
      'uptime':command(['uptime']).strip(),'uname':command(['uname','-a']).strip(),
      'cpu':command(['sysctl','-n','machdep.cpu.brand_string']).strip(),
      'build_sha256':sha(REC/'build.json'),'manifest_sha256':freeze['manifest_sha256']}
    destination.mkdir()
    (destination/'build.json').write_text(json.dumps(receipt,indent=2)+'\n')
    jobs = [(conn,arm) for conn in sorted({r['connection'] for r in rows})
            for arm in ['proto','proto-novec','zlib-ng','system-zlib']]
    rng = random.Random(146763)
    for round_number in range(rounds):
        rng.shuffle(jobs)
        with (destination/f'round-{round_number}.jsonl').open('x') as output:
            for conn,arm in jobs:
                messages = [r for r in rows if r['connection'] == conn]
                reps = min(2048,max(64,67108864//sum(r['plain_bytes'] for r in messages)))
                binary = (BUILD if arm.startswith('proto') else EXT/'build')/(arm+'-bench')
                args = [binary,EXT,EXT/'build'/(conn+'.tsv'),reps,0]
                uptime = command(['uptime']).strip()
                records = [json.loads(l) for l in command(args).splitlines()]
                assert len(records) == len(messages)
                for record in records:
                    row = messages[record['index']]
                    record.update({k:row[k] for k in ['id','connection','split','cell']})
                    record.update(arm=arm,round=round_number,session=session,uptime=uptime)
                    output.write(json.dumps(record)+'\n')
                output.flush()
        print(session,round_number,'complete',flush=True)
    env.update(end_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),end_uptime=command(['uptime']).strip())
    (REC/(session+'-environment.json')).write_text(json.dumps(env,indent=2)+'\n')

def analyze(sessions):
    all_samples = []
    for session in sessions:
        for p in sorted((REC/session).glob('round-*.jsonl')):
            all_samples.extend(json.loads(l) for l in p.read_text().splitlines())
    groups = defaultdict(list)
    for r in all_samples:
        groups[r['session'],r['id'],r['arm']].append(r)
    cells = defaultdict(lambda:{'ns':0,'bytes':0,'messages':0})
    for (session,id_,arm),rows in groups.items():
        assert len(rows) == json.loads((REC/(session+'-environment.json')).read_text())['rounds']
        cell = cells[session,rows[0]['cell'],arm]
        cell['ns'] += statistics.median(r['ns'] for r in rows)
        cell['bytes'] += rows[0]['bytes']; cell['messages'] += 1
    table = []
    lines = ['[observed] Unofficial shared Studio A; decimal inflated MB/s. Ratios are time / reference.',
      '', '| Session / cell | zlib-ng MB/s | system MB/s | C MB/s | C / ng | C / system | no-vec MB/s | no-vec / ng | no-vec / system |',
      '|---|---:|---:|---:|---:|---:|---:|---:|---:|']
    for session in sessions:
        for cell in ['control','dispatch','ready-base','ready1m','ready3m','dictionary-test']:
            values = {arm:cells[session,cell,arm] for arm in ['proto','proto-novec','zlib-ng','system-zlib']}
            mb = {arm:v['bytes']*1000/v['ns'] for arm,v in values.items()}
            ratios = {arm:{base:values[arm]['ns']/values[base]['ns'] for base in ['zlib-ng','system-zlib']} for arm in ['proto','proto-novec']}
            table.append({'session':session,'cell':cell,'values':values,'MB_per_s':mb,'relative_time':ratios})
            lines.append(f"| {session} / {cell} | {mb['zlib-ng']:.0f} | {mb['system-zlib']:.0f} | {mb['proto']:.0f} | {ratios['proto']['zlib-ng']:.3f} | {ratios['proto']['system-zlib']:.3f} | {mb['proto-novec']:.0f} | {ratios['proto-novec']['zlib-ng']:.3f} | {ratios['proto-novec']['system-zlib']:.3f} |")
    label = '-'.join(sessions)
    (REC/(label+'-cells.json')).write_text(json.dumps(table,indent=2)+'\n')
    (REC/(label+'-table.md')).write_text('\n'.join(lines)+'\n')
    checked = sum(r['reps'] for r in all_samples)
    print('\n'.join(lines)); print('Checked timed message calls:',checked)
    print('Gate:',all(r['relative_time']['proto']['zlib-ng'] <= 1.10 for r in table))

if __name__ == '__main__':
    if sys.argv[1] == 'build':
        build()
    elif sys.argv[1] == 'run':
        run(sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 7)
    elif sys.argv[1] == 'analyze':
        analyze(sys.argv[2:])

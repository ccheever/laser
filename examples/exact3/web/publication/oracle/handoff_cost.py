"""Run each side of the already compared page, cache, notes and embed cases."""
from pathlib import Path
import json, os, platform, statistics, subprocess

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'publication'
src=Path(os.environ['RUST_TREE'])/'web/src'
env=dict(os.environ,TMPDIR=str(work),BINDINGS=str(work/'publication.rs'),PRIVATE_TAG=str(work/'tag.rs'),
         PRIVATE_HISTORY=str(work/'history.rs'),PRIVATE_BUNDLE=str(work/'bundle.rs'),HAPTIC_JS=str(src/'press-haptic.js'))
# Use the private bodies extracted in the differential check. Select an
# arm before timing and consume the whole result of each operation.
code=(work/'handoff.rs').read_text()
assert '1_000_000' in code and code.count('assert_eq!(')==5
code=code.replace('1_000_000','12_000')
code=code.replace('    session::run();','''    let mixed=std::env::args().nth(1).unwrap()=="k";
    let start=std::time::Instant::now();
    session::run(mixed);''')
code=code.replace('    println!("{}",12_000);','''    let ns=start.elapsed().as_nanos();
    std::fs::write(std::env::args().nth(2).unwrap(),ns.to_string()).unwrap();''')
code=code.replace('pub fn run() {','pub fn run(mixed:bool) {').replace('            dev.compiler.current=i;\n            dev.compiler.passed=i%3!=0;\n            let (result,paths)=if i%2!=0 {dev.build_observed(&options)}',
'''            if !mixed {
                std::hint::black_box(stock::step(&mut reference,&options,i));
                continue;
            }
            dev.compiler.current=i;
            dev.compiler.passed=i%3!=0;
            let (result,paths)=if i%2!=0 {dev.build_observed(&options)}''')
code=code.replace('assert_eq!((dev.compiler.seen','std::hint::black_box((dev.compiler.seen')
code=code.replace('),stock::step(&mut reference,&options,i));','));')
code=code.replace('admission::run(i,&s);','admission::run(i,&s,mixed);').replace('pub fn run(i:u32,s:&str)','pub fn run(i:u32,s:&str,mixed:bool)')
code=code.replace('assert_eq!(mixed::build_recorded_embed(&o,&embed,recording),stock::build_recorded_embed(&o,&embed,recording));',
'''std::hint::black_box(if mixed {mixed::build_recorded_embed(&o,&embed,recording)}
            else {stock::build_recorded_embed(&o,&embed,recording)});''')
code=code.replace('notes(i,&s);','notes(i,&s,mixed);').replace('fn notes(i:u32, s:&str)','fn notes(i:u32, s:&str,mixed:bool)')
for label,result in [('page_bytes','html'),('publication_notes','outcome.text')]:
    pos=code.index('let actual='+label)
    end=code.index(';',pos)+1
    assertion=code.index('assert_eq!(actual,'+result,end)
    code=(code[:pos]+'if mixed { '+code[pos:end]+' std::hint::black_box(actual); } else { '+
          code[end:assertion]+'std::hint::black_box('+result+'); }'+code[code.index(';',assertion)+1:])
assert code.count('assert_eq!(')==1 and 'assert_eq!(job.phase,1)' in code and code.count('std::hint::black_box(')==7
source=work/'handoff_cost.rs'
source.write_text(code)
binary=source.with_suffix('')
subprocess.run(['rustc','--edition=2021','-Awarnings','-O',source,'@'+str(work/'rust.args'),
                '-L',work,'-lstatic=publication','-o',binary],env=env,check=True)

def sample(arm):
    path=work/'handoff.ns'
    pid=os.posix_spawn(str(binary),[str(binary),arm,str(path)],env)
    _,status,usage=os.wait4(pid,0)
    assert status==0
    return int(path.read_text()),usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024)

samples=[]
for i in range(11):
    pair={arm:sample(arm) for arm in (['k','rust'] if i%2 else ['rust','k'])}
    r,k,t=pair['rust'],pair['k'],sample('rust')
    samples.append([r[0],k[0],t[0],r[1],k[1],t[1]])

def ratios(col):
    return statistics.quantiles([row[col]/row[0] for row in samples],n=4,method='inclusive')
report=dict(compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],host=platform.platform(),
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            cases_per_operation=12000,operations=['cache','notes','embed','page'],
            columns=['rust_ns','k_ns','rust_repeat_ns','rust_rss_bytes','k_rss_bytes','rust_repeat_rss_bytes'],
            medians=list(map(statistics.median,zip(*samples))),paired_ratio=ratios(1),repeat_ratio=ratios(2),samples=samples)
print(report['medians'],report['paired_ratio'],report['repeat_ratio'])
(work/'handoff-cost.json').write_text(json.dumps(report,indent=2)+'\n')

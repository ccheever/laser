from check import rust,work,run,bits
from pathlib import Path
import shutil, json,resource

def pixels():
    raw=(rust/'apple/tool/tests/appearance/paint_pixels.rs').read_text()
    def take(a,b): return raw[raw.index(a):raw.index(b,raw.index(a))]
    typ=take('struct Pixels {','impl Pixels')+'impl Pixels {\n'+take('    fn rgb(', 'fn capture(')
    region=take('struct Region {','    fn read(record:')+'}\n'
    (work/'pixels.in').write_text(typ+region)
    corner=take('fn on_corner_aa(', 'fn compare(')
    folder=work/'math'
    folder.mkdir(exist_ok=True)
    for name in ['Cargo.lock','Cargo.toml']:
        shutil.copyfile('oracle/math/'+name,folder/name)
    shutil.copyfile('oracle/corner.rs',folder/'main.rs')
    (folder/'corner.in').write_text(take('struct Region {','impl Region')+
        corner.replace('fn on_corner_aa','fn platform_corner')+
        corner.replace('(x - radius).hypot(y - radius)','libm::hypot(x - radius,y - radius)'))
    rows=list(map(json.loads,run('cargo run --release --offline --locked'.split(),folder)[0].splitlines()))
    diffs=[r.pop(-2) for r in rows]
    mismatches=sum(r.pop()!=r[6] for r in rows)
    return rows,dict(inputs=len(rows),hypot_differences=sum(d!=0 for d in diffs),max_ulp=max(diffs),corner_differences=mismatches)

def corner_call(row):
    _,x,y,r,b,m,expected,hypot=row
    u=(48-x if x>24 else x)-r
    v=(32-y if y>16 else y)-r
    return (f'base_hypot(x: f64_to_bits({bits(u)}), y: f64_to_bits({bits(v)}))=={hypot} and '+
            f'at_appearance_corner(x: {bits(x)}, y: {bits(y)}, w: 48.0, h: 32.0, radius: {bits(r)}, border: {bits(b)}, corners: {m})=={str(expected).lower()}')

def bench():
    pixels()
    shutil.copyfile('oracle/bench.rs',work/'bench.rs')
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-l','static=appearance'])
    result=[]
    for i in range(7):
        sample={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            # Measure a single child in a fresh Python process to avoid
            # charging compiler RSS to a benchmark executable.
            code="""import resource,subprocess,sys
print(subprocess.check_output(['./bench',sys.argv[1]],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"""
            ns,hits,rss=map(int,run(['python3','-c',code,arm])[0].split())
            sample[arm]=dict(ns=ns,hits=hits,maxrss=rss)
        print(sample,flush=True)
        result.append(sample)
    Path('benchmark.json').write_text(json.dumps(result,indent=2)+'\n')

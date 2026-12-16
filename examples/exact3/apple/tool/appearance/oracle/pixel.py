from check import rust,work,run,bits
from pathlib import Path
import shutil, json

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
    raster_inputs(take,folder)
    shutil.copyfile('oracle/corner.rs',folder/'main.rs')
    (folder/'corner.in').write_text(take('struct Region {','impl Region')+
        corner.replace('fn on_corner_aa','fn platform_corner')+
        corner.replace('(x - radius).hypot(y - radius)','libm::hypot(x - radius,y - radius)'))
    rows=list(map(json.loads,run('cargo run --release --offline --locked'.split(),folder)[0].splitlines()))
    frames=[r for r in rows if r[0]!='corner']
    rows=[r for r in rows if r[0]=='corner']
    diffs=[r.pop(-2) for r in rows]
    mismatches=sum(r.pop()!=r[6] for r in rows)
    return frames+rows,dict(inputs=len(rows),hypot_differences=sum(d!=0 for d in diffs),max_ulp=max(diffs),corner_differences=mismatches)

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
    (work/'benchmark.json').write_text(json.dumps(result,indent=2)+'\n')

def raster_inputs(take,folder):
    # Preserve the entire channel and pixel walk. The fixture's diagnostics
    # expose the three counts, which we record before formatting the text.
    shapes=take('for (label, radius, border, corners) in [','] {').split(' in [')[1]
    frame=take('struct Pixels {','impl Pixels')+'impl Pixels {\n'+take('    fn rgb(', 'fn capture(')
    ready=take('if tones[1][0] >',' {').removeprefix('if ')
    sharp=take('assert!(reference[0] >',', "').removeprefix('assert!(')
    blur=take('assert!(blur[1] >',', "').removeprefix('assert!(')
    (folder/'raster.in').write_text(frame+'''
const SHAPES:[(&str,f64,f64,u8);16]=['''+shapes+'''];
fn blur_result(tones:[[usize;2];2], attempt:usize)->u32 {
    if attempt<16 && !('''+ready+''') {return 0;}
    let [blur,reference]=tones;
    if !('''+sharp+''') {return 1;}
    if !('''+blur+''') {return 2;}
    3
}
''')
    body=take('        let mut max = 0;', '        let result = format!')
    (folder/'compare.in').write_text('{\n'+body+r'''
        println!(r#"["raster",{id},{},{},{corners},{},{max},{different},{defect}]"#,
                 radius*scale,border*scale,label=="Bordered short pill");
    }''')
    shutil.copyfile('oracle/raster.rs',folder/'raster.rs')

def raster_call(row):
    _,i,r,b,m,short,maximum,different,defect=row
    return (f'at_appearance_sample(index: {i}, radius: {bits(r)}, border: {bits(b)}, corners: {m}, '+
            f'short: {str(short).lower()}, maximum: {maximum}, different: {different}, defect: {defect})')

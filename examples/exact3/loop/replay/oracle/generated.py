"""Append an independent differential to an isolated, stock test crate."""
import shutil,re,json
from pathlib import Path

def compare(c, rounds=1_000_000):
    folder=c.work/'examples'
    shutil.rmtree(folder/'loop')
    shutil.copytree(c.tree/'loop',folder/'loop',copy_function=shutil.copy)
    src=folder/'loop/src/hourly'
    shutil.copy(c.stage/'abi/replay.rs',src/'abi.rs')
    with src.with_suffix('.rs').open('a') as f:
        f.write('\nmod abi;\n')
    with (src/'timings.rs').open('a') as f:
        f.write('\n'+Path('oracle/generated.rs').read_text().replace('round<1_000_000u32',f'round<{rounds}u32'))
    catalog=Path('../units/oracle/report_data.rs').read_text()
    with (src.parent/'units.rs').open('a') as f:
        f.write('\n'+catalog.replace('fn lo_report_catalog(', 'pub(crate) fn lo_report_catalog(').replace('super::Platform','Platform').replace('super::copy_signature','copy_signature'))
    with (src/'layout.rs').open('a') as f:
        f.write('\n'+Path('oracle/selection.rs').read_text().replace('round<1_000_000u32',f'round<{rounds}u32'))
    build=folder/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
        println!(r"cargo:rustc-link-search=native={c.stage}");
        println!("cargo:rustc-link-lib=static=replay");'''))
    args=c.cargo+['lo_replay_generated','--nocapture']
    log=c.run(args,cwd=folder)
    (c.work/'generated.log').write_text(log)
    m=re.search(r'REPLAY_GENERATED (\d+) (\[.+\])',log)
    assert m and int(m[1])==rounds and f'REPLAY_SELECTION {rounds}' in log and '2 passed; 0 failed' in log
    return dict(command=' '.join(args),per_entry=int(m[1]),entries=['decode','parse','paths','conflicts','prefix','provisional','compact','assign','members','directories','compilation','views','durations'],
                totals=dict(zip(['decoded','parsed','conflicts','prefix_errors','written','invalid_utf8'],json.loads(m[2]))))

if __name__=='__main__':
    import check as c
    r=compare(c)
    (c.work/'generated.json').write_text(json.dumps(r))
    print(r)

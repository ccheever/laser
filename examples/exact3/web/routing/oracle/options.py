"""Project plan flags and supply visible sibling fragments to the Rust writers."""
import shutil
from pathlib import Path

def collect(w,src,run,refresh=False):
    s=(src/'route_requests.rs').read_text()
    start=s[s.index('pub(crate) fn startup_activation('):s.index('fn startup_carrier(')]
    start=start.replace('controls: &crate::control::Hooks','ordinary: bool, activates: bool')
    start=start.replace('controls.ordinary','ordinary').replace('controls.activates_early()','activates')
    start=start.replace('crate::control::admission::writer();','')
    for which in ['true','refused']:
        start=start.replace(f'controls.finish_adoption(js, cold_press, "{which}");',f'js.push_str("{which}");')
    r=(src/'routes.rs').read_text()
    nav=r[r.index('fn navigation_helpers('):r.index('pub(crate) fn enabled(')]
    nav=nav.replace('plan: &Plan,','flags:u32,')
    nav=nav[:nav.index('    let authored =')]+'''    let authored=flags&32!=0;
'''+nav[nav.index('    let (mode, reset)'):]
    nav=nav.replace('crate::active::events::hover(plan)','flags&64!=0')
    nav=nav[:nav.index('    if plan.facts.route_href.get()')]+'''    if flags&512!=0 || (flags&128!=0 && flags&1024!=0) {
        js = "HREF".to_owned() + &js;
    }
'''+nav[nav.index('    let prepare ='):]
    nav=nav.replace('crate::regions::redirects(plan)','flags&256!=0').replace('plan.facts.tx_split','flags&128!=0')
    nav=nav.replace('crate::tx_opt::TX_NAV_HANDLER','"TX"')
    hooks=r[r.index('fn checked_route_hooks('):r.index('// A declared visit frame')]
    shutil.copy(src/'route-links.js',w)
    ref=(w/'reference.rs').read_text()
    body=ref[:ref.rindex('}')]+start+'}\nuse active::events::replace_once;\n'+hooks+nav
    body+="""
fn main() {
    for f in [0u32,1,2,4,8,16,32,64,128,256,512,1023,18,24,26,192,264,272,514,528,768,786,1022,1024,1152,258,2047] {
        let bit=|m:u32|f&m!=0;
        let emit=|op:&str,s:&str| {
            print!("{op}\\t{f}\\t");
            for b in s.bytes(){print!("{b:02x}");}
            println!();
        };
        if f<1024 {
            let mut js=String::new();
            requests::startup_activation(&mut js,bit(1),bit(2),bit(4),bit(8),bit(16),bit(32),bit(64),bit(128),bit(256),bit(512));
            emit("startup",&js);
        }
        emit("navigation",&navigation_helpers(f,bit(1),bit(2),bit(4),bit(8),bit(16)).unwrap());
    }
}
"""
    (w/'options.rs').write_text(body)
    run('rustc','--edition=2021','-O',w/'options.rs','-o',w/'options')
    data=run(w/'options')
    p=Path('oracle/options.tsv')
    if refresh:p.write_text(data)
    assert data==p.read_text()

def cases():
    for line in Path('oracle/options.tsv').read_text().splitlines():
        op,flags,res=line.split('\t')
        args='cold: b"true", refused: b"refused"' if op=='startup' else 'href: b"HREF", tx: b"TX"'
        yield op,flags,args,res

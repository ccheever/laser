import re
def harvest(crate, examples):
    from pathlib import Path
    (examples/"packing.rs").write_bytes(Path("oracle/adapter/packing.rs").read_bytes())
    calls=[]
    src='use super::*;\n'
    for i,file in enumerate(['tests.rs','beta_roster_tests.rs']):
        text=(crate/'src'/file).read_text()
        calls+=['suite'+str(i)+'::'+n+'();' for n in re.findall(r'#\[test\]\s*fn (\w+)',text)]
        text=text.replace('#[test]\nfn ', 'pub fn ')
        for fun in ('verify_beta_roster','verify_b1_promotion','scan_release_artifacts','verify_decentralized_digest_pin'):
            text=text.replace(fun+'(', 'crate::record_'+fun+'(')
        src+='mod suite'+str(i)+' {\n'+text+'\n}\n'
    (examples/'cases.rs').write_text(src+'pub fn run(){'+''.join(calls)+'}')

"""Instrument only the example's call sites, leaving the oracle library intact."""
import re

def harvest(crate, examples):
    source = (crate/'src/tests.rs').read_text()
    names = re.findall(r'#\[test\]\s*fn (\w+)', source)
    assert names and len(set(names))==len(names)
    source = source.replace('#[test]\nfn ', 'fn ')
    source = source.replace('OAuthClient::new(', 'crate::Probe::new(')
    for method, probe, borrow in [('finish_refresh','finish','&mut '), ('authorize_retry_after_401','retry','&')]:
        source, n = re.subn(r'(\w+)\s*\.'+method+r'\(',r'crate::'+probe+'('+borrow+r'\1,',source)
        assert n
    (examples/'cases.rs').write_text(source+'\npub fn run(){'+''.join(n+'();' for n in names)+'}\n')

import re

def harvest(crate, examples):
    # The scratch example imports the original module. The macOS-only ignored
    # swiftc probes run separately with ./check.sh swift.
    s=(crate/'src/tests.rs').read_text()
    names=re.findall(r'#\[test\]\s*fn (\w+)',s)
    assert names and len(set(names))==len(names)
    s=s.replace('#[test]\nfn ', 'fn ')
    s=s.replace('include_bytes!("lib.rs")','include_bytes!("../src/lib.rs")')
    s=s.replace('include_bytes!("native.rs")','include_bytes!("../src/native.rs")')
    s=s.replace('NativeNotificationsHost::new(', 'crate::Probe::new(')
    s=s.replace('host: &mut NativeNotificationsHost', 'host: &mut crate::Probe')
    s=s.replace('validate_tap_url(', 'crate::record_url(')
    (examples/'cases.rs').write_text(s+'\npub fn run(){'+''.join(n+'();' for n in names)+'}\n')

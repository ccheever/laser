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


def platform_replay(crate):
    """Replay three source-only tests in a separate module in the fault harness."""
    source = (crate/'src/tests.rs').read_text()
    helpers = source[source.index("fn body_of<'a>"):source.index("/// The Android manifest fragment")]
    start = source.index('#[test]\nfn android_manifest_declares_')
    end = source.index('#[test]\nfn regression_tap_url_', start)
    cases = helpers + source[start:end]
    names = re.findall(r'#\[test\]\s*fn (\w+)', cases)
    assert len(names) == 3
    for method in ('find', 'contains', 'matches', 'strip_prefix'):
        assert '.'+method+'(' in cases
        cases = cases.replace('.'+method+'(', '.k_'+method+'(')
    with (crate/'src/lib.rs').open('a') as out:
        out.write('\n#[cfg(test)] mod platform_replay {\n')
        out.write(r'''
trait FixtureSearch {
    fn k_find(&self, needle: &str) -> Option<usize>;
    fn k_contains(&self, needle: &str) -> bool;
    fn k_matches<'a>(&'a self, needle: &'a str) -> impl Iterator<Item = ()> + 'a;
    fn k_strip_prefix(&self, needle: &str) -> Option<&str>;
}
impl FixtureSearch for str {
    fn k_find(&self, needle: &str) -> Option<usize> {
        let index = crate::k::base_find(self.as_bytes(), needle.as_bytes(), 0).unwrap();
        let position = usize::try_from(index).ok();
        assert_eq!(position, self.find(needle), "fixture search {needle:?}");
        position
    }
    fn k_contains(&self, needle: &str) -> bool {
        self.k_find(needle).is_some()
    }
    fn k_matches<'a>(&'a self, needle: &'a str) -> impl Iterator<Item = ()> + 'a {
        assert!(!needle.is_empty());
        let mut rest = self;
        std::iter::from_fn(move || {
            let start = rest.k_find(needle)?;
            rest = &rest[start + needle.len()..];
            Some(())
        })
    }
    fn k_strip_prefix(&self, needle: &str) -> Option<&str> {
        (self.k_find(needle) == Some(0)).then(|| &self[needle.len()..])
    }
}
''')
        out.write(cases+'\n}\n')
    return names


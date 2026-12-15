"""Private methods no public caller enters after replacing its whole body."""
def install(src):
    for module,probe in {
        'request_socket': '''
impl Request {
    #[doc(hidden)]
    pub fn probe_socket() {
        for (s,want) in [("ws:x",true),("WSS:x",true),("http:x",false),("w",false)] {
            assert_eq!(Request::get(s).socket_url(),want);
        }
    }
}
''',
        'local_network': '''
#[doc(hidden)]
pub fn probe_states(){
    for n in 0..=255u8 {
        let state=State::from_u8(n);
        assert_eq!(state,[State::Granted,State::Prompt,State::Denied,State::Unknown][n.min(3) as usize]);
        assert_eq!(state.to_u8(),n.min(3));
    }
}
''',
        'store': '''
#[doc(hidden)]
pub fn probe_presence(){
    use crate::presence::Occupancy;
    let mut s=Store::new("secret.keep key user-presence",[]);
    assert!(s.writes_locked("key"));
    assert!(!s.writes_locked("other"));
    s.set_presence_capable(false);
    assert!(s.set_locked("key","value").is_err());
    s.set_presence_capable(true);
    s.set_locked("key","value").unwrap();
    assert_eq!(s.occupancy("key"),Some(Occupancy::Locked));
    assert_eq!(s.writes().len(),1);
    s.absent("key");
    assert_eq!(s.occupancy("key"),Some(Occupancy::Absent));
    s.written_plain("key");
    assert_eq!(s.occupancy("key"),Some(Occupancy::Plain));
    assert!(!s.writes_locked("key"));
}
'''
    }.items():
        path=src/(module+'.rs')
        s=path.read_text()
        at=s.index('#[cfg(test)]') if '#[cfg(test)]' in s else len(s)
        path.write_text(s[:at]+probe+s[at:])

use percent_encoding::{AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_encode, percent_decode};
const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');
const QUERY: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'#').add(b'<').add(b'>');
const SPECIAL: &AsciiSet = &QUERY.add(b'\'');
const PATH: &AsciiSet = &QUERY.add(b'?').add(b'^').add(b'`').add(b'{').add(b'}');
const USERINFO: &AsciiSet = &PATH.add(b'/').add(b':').add(b';').add(b'=')
    .add(b'@').add(b'[').add(b'\\').add(b']').add(b'|');
const SEGMENT: &AsciiSet = &PATH.add(b'/').add(b'%');
const COMPONENT: &AsciiSet = &USERINFO.add(b'$').add(b'%').add(b'&').add(b'+').add(b',');
const SETS: [&AsciiSet;13]=[
    &AsciiSet::EMPTY,CONTROLS,NON_ALPHANUMERIC,
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~'),
    FRAGMENT,QUERY,SPECIAL,PATH,USERINFO,SEGMENT,&SEGMENT.add(b'\\'),COMPONENT,
    &COMPONENT.add(b'!').add(b'\'').add(b'(').add(b')').add(b'~'),
];
fn encoded(s:&[u8],set:&'static AsciiSet)->Vec<u8> {
    percent_encode(s,set).collect::<String>().into_bytes()
}
fn mask(set:&'static AsciiSet)->[u8;16] {
    let mut data=[0;16];
    for x in 0..128u8 {
        if encoded(&[x],set)!=[x] {data[(x/8) as usize]|=1<<(x%8);}
    }
    data
}

"""Pass the original provider results through the K stamp prefix."""
def before_claim(s):
    i=s.index("pub(super) fn stamp_with_session")
    head,s=s[:i],s[i:]
    s=s.replace('    if previous.is_none() {','''    let mut job=[0u64;14];
    let mut advance=|step:u32,value:u32|{
        let sequence=job[1];
        k::at_prebuilt_stamp(&mut job,1,sequence,step,0,value,false).unwrap()
    };
    let prior=previous.map_or(0,|p|1+u32::from(p.manifest().declared));
    assert_eq!(advance(0,prior),1);
    if advance(1,0)==2 {''',1)
    s=s.replace('        resident::Resident::check(session, app)?;', '''        resident::Resident::check(session, app)?;
        assert_eq!(advance(2,0),3);''',1)
    s=s.replace('if previous.is_some_and(|publication| publication.manifest().declared) && !manifest.declared {',
                'if advance(3,u32::from(manifest.declared))==42 {',1)
    s=s.replace('    if previous.is_some() {\n        resident::Resident::check(session, app)?;',
                '''    if advance(4,0)==5 {
        resident::Resident::check(session, app)?;
        assert_eq!(advance(5,0),6);''',1)
    s=s.replace('    let (surfaces, vector_data)', '    assert_eq!(advance(6,0),7);\n    let (surfaces, vector_data)',1)
    s=s.replace('    let output = output()?;', '''    let mut output=match advance(7,0) {
        8=>output()?,
        _=>unreachable!("invalid claim request"),
    };
    assert_eq!(advance(8,0),9);''',1)
    s=s.replace('    let prepared = if kind.draws() {','    let prepared = if advance(9,kind as u32)==10 {',1)
    return head+s

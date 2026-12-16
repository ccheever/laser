pub(super) fn row_directory(c: &Command, unit: Option<&crate::units::Unit>) -> String {
    let mut parts = Vec::new();
    let mut text = Vec::new();
    for part in [Some(c.command.as_str()),unit.and_then(|u|u.build_prepare.as_deref()),
        unit.and_then(|u|u.tool_build.as_deref())]
        .into_iter().chain(c.units.iter().map(|s|Some(s.as_str()))) {
        parts.push(part.map_or(u64::MAX,|s|{
            let span=(u64::from(u32::try_from(text.len()).unwrap())<<32)|u64::from(u32::try_from(s.len()).unwrap());
            text.extend_from_slice(s.as_bytes());
            span
        }));
    }
    let mut output=[0;64];
    let mut scratch=vec![0;8*parts.len()+text.len()];
    assert_eq!(super::abi::lo_replay_directory(&mut parts,&text,&mut scratch,&mut output).unwrap(),0);
    String::from_utf8(output.to_vec()).unwrap()
}

let mut sh=DeterministicShaper{em:1.0};
for (text,plain) in [
    ("abc def ghi jkl mno",false),("a  bc def\n ghi jkl",false),
    ("abc e\u{301} def",false),("prefix ابت ",false),("ا\u{200d}ب   ث 123",false),
    ("----- a א",true),("🇦🇧🇨🇩🇪🇫🇬",false),("one two three four five six",false),
    ("words before א . . . א tail text",false),
] {
    let style=TextStyle{unicode_bidi:if plain{UnicodeBidi::Plaintext}else{UnicodeBidi::Normal},..Default::default()};
    let state=ParagraphState::new(text.into(),style,Settings{width:LayoutUnit::from_raw(8*64),..Default::default()},Epoch(1),&mut sh,None).unwrap();
    let p=&state.cache[0].artifacts;
    let data=p.edit.as_ref().unwrap();
    let mut row=vec![p.flow.cells.len()as u32,p.runs.len()as u32,data.cluster_starts.len()as u32,
        data.checkpoints.len()as u32,p.breaks.len()as u32,p.flow.text.len()as u32,
        p.itemization.committed_through as u32,(!plain)as u32];
    for i in 0..p.flow.cells.len(){
        row.extend([p.flow.byte(i)as u32,p.flow.byte(i+1)as u32,p.flow.source_start(i)as u32,p.flow.source_end(i)as u32,p.flow.cells[i].ch() as u32,p.bidi.level(i).map_or(255,u32::from)]);
    }
    for r in &p.runs {row.extend([r.run.bytes.start as u32,r.run.bytes.end as u32,r.run.script as u32]);}
    row.extend(&data.cluster_starts);
    row.extend(data.checkpoints.iter().map(|c|c.byte as u32));
    row.extend(p.breaks.iter().map(|b|b.byte()as u32));
    row.extend(p.flow.text.bytes().map(u32::from));
    let bytes:Vec<_>=text.char_indices().map(|(i,_)|i).chain([text.len()]).collect();
    row.push(bytes.len()as u32);
    for byte in bytes{
        let i=state.lines.partition_point(|l|l.source.end<=byte).min(state.lines.len()-1);
        row.extend([state.lines[i].source.start as u32,state.cache[i].local.start as u32,byte as u32,
            state.expanded_edge(byte,true)as u32,state.expanded_edge(byte,false)as u32]);
    }
    for (byte,_) in p.flow.text.char_indices(){
        let r=restart(p,byte);
        let safe=p.runs.iter().find(|r|r.run.bytes.end>byte).is_some_and(|r|r.safe_at(byte));
        row.extend([byte as u32,safe as u32,r.is_some() as u32]);
        if let Some(r)=r {
            row.extend([data.checkpoints.iter().rposition(|c|*c==r.bidi).unwrap()as u32,
                p.breaks.iter().position(|b|b.byte()==byte).unwrap()as u32,r.next_script as u32,
                r.next_level.map_or(255,u32::from),r.previous_level.map_or(255,u32::from),u32::MAX]);
        }
    }
    emit(&row);
}

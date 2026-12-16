use crate::{edits, random, Seed, Seeds};

// Compare the same adapter driver that handles a splice in a resident edit.
// Mix edits of existing values and deliberate insertions with every refusal
// possible before the validation callback. Five seeds, including no seed.
pub fn generate() {
    let mut state = 0xe42195a731;
    let mut counts = [0u64; 8];
    let mut insertions = 0;
    let mut replacements = 0;
    let mut second_file = 0;
    for i in 0..1_000_000 {
        let mode = i % 5;
        let seeds = Seeds([None, Some(Seed::FieldAnywhere), Some(Seed::InsertBare),
            Some(Seed::SpanShort), Some(Seed::NulIgnored)][mode]);
        let mut pick = |limit| random(&mut state) % limit;
        let ty = ["X","Y","a::Type","X","Z"][pick(5)];
        let key = ["one","x.0","2","a","x.y","a_"][pick(6)];
        let path = match pick(16) {
            0 => format!("Bad!/{}", key),
            1 => format!("{ty}/{key}/+1"),
            2 => format!("{ty}/absent"),
            3 => String::new(),
            _ => {
                let step = ["","/b","/d/0","/d/0001","/d/2","/e/1","/h/y","/o/f",
                    "/new","/new/sub","/leaf","/d/18446744073709551615",
                    "/0","/e/03","/d/0/x","/d/18446744073709551616","/t/n",
                    "/z/b","/e","/inner","/g/field","/3.4","/h/","/f/n"][pick(24)];
                format!("{ty}/{key}{step}")
            }
        };
        let row = match pick(12) {
            0 => "1".into(),
            1 => "[2,3]".into(),
            2 => "Some(123)".into(),
            3 => "{}".into(),
            4 => "{bad".into(),
            _ => format!("{{b: {}, d: [{{x: 2}}, 3], e: (5,6), h: {{y: \"λ\"}}, o: Some(1), g: {{}}, z: {{b: 0}}}}",pick(5000)),
        };
        let header = ["table","looks"][pick(2)];
        let tail = ["", "\n", " // end\r\n", "\n  other 11\n"][pick(4)];
        let text = format!("{header} of {ty}\n  {key} {row}{tail}");
        let mut files = Vec::new();
        match pick(6) {
            0 => files.push(("another.scene".into(),"table of Other\n  a 0\n".into())),
            1 => files.push(("first.scene".into(),format!("table of {ty}\n  other 1\n"))),
            _ => (),
        }
        if pick(20)!=0 { files.push(("target.scene".into(),text)); }
        let space = ["", "\u{2002}", "\u{a0}", "\u{3000}", "\t \r\n"][pick(5)];
        let mut value = ["foo","[]","123","\"a\\n\"","(#fff,1)","(2,3)","Some(2)","{a:4}",
             "[1,2]", "1 // trailing", "1 2", "", "(", "\"bad", "\0", "{}", "-1"][pick(17)].to_owned();
        if i%101==0 { value = format!("{}0{}", "[".repeat(31+mode), "]".repeat(31+mode)); }
        if i%113==0 { value = "x".repeat(254+mode); }
        let value = format!("{space}{value}{space}");
        let expected = edits::splice(&files,&path,&value,seeds);
        let actual = edits::draft::splice(&files,&path,&value,seeds);
        assert_eq!(actual,expected,"round={i} seed={mode} files={files:?} path={path:?} value={value:?}");
        match actual {
            Ok(edit) => {
                counts[0]+=1;
                if edit.was.is_none() {insertions+=1;} else {replacements+=1;}
                if edit.file>0 {second_file+=1;}
            }
            Err(e) => counts[e.why as usize+1]+=1,
        }
    }
    assert!(counts.iter().all(|&n| n>0) && insertions>0 && replacements>0 && second_file>0);
    println!("{} {insertions} {replacements} {second_file}",counts.map(|n| n.to_string()).join(" "));
}

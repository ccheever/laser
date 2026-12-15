// chord_codes accepts a Rust &str. Include scalar boundaries and every
// ASCII byte. Invalid UTF-8 is only representable at the wire boundary.
use super::ca;
use std::io::{BufRead,BufReader,BufWriter,Write};
use std::fs::File;

pub fn run(compare:bool){
    let path=std::path::PathBuf::from(std::env::var_os("TMPDIR").unwrap()).join("chords.txt");
    let mut input=compare.then(||BufReader::new(File::open(&path).unwrap()));
    let mut output=(!compare).then(||BufWriter::new(File::create(&path).unwrap()));
    let mut seed=0xa3ca7b19u32;
    let mut next=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed as usize};
    let modifiers=["Meta","Control","Alt","Shift","Meta","Control","Alt","Shift","","","Ctrl","alt"," ","Shift\n","métà"];
    let keys=[""," ","+","++","Plus","Space","Escape","Delete","Insert","ArrowUp","Home","End","Enter","Tab","Backspace","PageUp","PageDown","F0","F1","F035","F35","F36","F255","F256","F000000000000000000000035","NumpadDivide","\0","\u{10ffff}","\u{2028}","💡"];
    let mut expected=String::new();
    let mut count=0usize;
    for i in 0..1_000_000 {
        let mut chord=String::new();
        let depth=if i%10007==0 {300} else {next()%7};
        for _ in 0..depth {
            chord.push_str(modifiers[next()%modifiers.len()]);
            chord.push('+');
        }
        match i%6 {
            0=>chord.push(char::from((next() % 256) as u8)),
            1=>chord.push_str(&format!("F{:0width$}",next()%300,width=next()%9)),
            2=>chord.push(char::from_u32((next()%0x110000) as u32).unwrap_or('\u{fffd}')),
            3=>chord.push_str(&"+".repeat(next()%9)),
            _=>chord.push_str(keys[next()%keys.len()]),
        }
        let answer=ca::chord_codes(&chord);
        let line=format!("{chord:?} {answer:?}\n");
        if let Some(reader)=&mut input {
            expected.clear();
            reader.read_line(&mut expected).unwrap();
            assert_eq!(line,expected,"generated chord {i}, input {chord:?}");
        }else {
            output.as_mut().unwrap().write_all(line.as_bytes()).unwrap();
        }
        count+=1;
    }
    if let Some(mut writer)=output {writer.flush().unwrap()}
    if let Some(mut reader)=input {assert!(reader.fill_buf().unwrap().is_empty())}
    println!("{count} generated chords");
}

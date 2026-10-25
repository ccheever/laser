use lexer_arm_d::{adapter, digest::sha256, extractor, manifest::Manifest, writer};
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["write",manifest,out] => {
            let m = Manifest::parse(&std::fs::read_to_string(manifest).map_err(|e| e.to_string())?)?;
            std::fs::write(out,writer::object(&m)?).map_err(|e| e.to_string())?;
            println!("wrote {out}: {} bytes in image, symbol {}",m.words.len()*4,m.symbol);
        }
        ["check",manifest,words,exe] | ["extract",manifest,words,exe,_] => {
            let m = Manifest::parse(&std::fs::read_to_string(manifest).map_err(|e| e.to_string())?)?;
            let literal = m.check_literal(&std::fs::read_to_string(words).map_err(|e| e.to_string())?)?;
            let file = std::fs::read(exe).map_err(|e| e.to_string())?;
            let image = extractor::extract(&file,&m,&literal)?;
            if args[0] == "extract" { std::fs::write(&args[4],&image.bytes).map_err(|e| e.to_string())?; }
            println!("equal: {} bytes file={:#x}..{:#x} vm={:#x} entry={:#x} imageSha256={} executableSha256={}",
                image.bytes.len(),image.file_range.start,image.file_range.end,image.virtual_address,image.entry_address,sha256(&literal),sha256(&file));
        }
        ["loaded"] => println!("{}",adapter::prepare()?),
        _ => return Err("usage: arm-d-image write MANIFEST OBJECT | check MANIFEST WORDS MACHO | extract MANIFEST WORDS MACHO RAW | loaded".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

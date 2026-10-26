use lexer_arm_d::{
    adapter, digest::sha256, elf_extractor, elf_writer, extractor, manifest::Manifest, writer,
};
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["write",manifest,out] | ["write-elf",manifest,out] => {
            let m = Manifest::parse(&std::fs::read_to_string(manifest).map_err(|e| e.to_string())?)?;
            let object = if args[0] == "write-elf" || cfg!(target_os = "linux") { elf_writer::object(&m)? } else { writer::object(&m)? };
            std::fs::write(out,object).map_err(|e| e.to_string())?;
            println!("wrote {out}: {} bytes in image, symbol {}",m.words.len()*4,m.symbol);
        }
        ["check",manifest,words,exe] | ["extract",manifest,words,exe,_] => {
            let m = Manifest::parse(&std::fs::read_to_string(manifest).map_err(|e| e.to_string())?)?;
            let literal = m.check_literal(&std::fs::read_to_string(words).map_err(|e| e.to_string())?)?;
            let file = std::fs::read(exe).map_err(|e| e.to_string())?;
            let (bytes,range,address,entry) = if file.starts_with(b"\x7fELF") {
                let image = elf_extractor::extract(&file,&m,&literal)?;
                (image.bytes,image.file_range,image.virtual_address,image.entry_address)
            } else {
                let image = extractor::extract(&file,&m,&literal)?;
                (image.bytes,image.file_range,image.virtual_address,image.entry_address)
            };
            if args[0] == "extract" { std::fs::write(&args[4],&bytes).map_err(|e| e.to_string())?; }
            println!("equal: {} bytes file={:#x}..{:#x} vm={:#x} entry={:#x} imageSha256={} executableSha256={}",
                bytes.len(),range.start,range.end,address,entry,sha256(&literal),sha256(&file));
        }
        ["loaded"] => println!("{}",adapter::prepare()?),
        _ => return Err("usage: arm-d-image write|write-elf MANIFEST OBJECT | check MANIFEST WORDS EXE | extract MANIFEST WORDS EXE RAW | loaded".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

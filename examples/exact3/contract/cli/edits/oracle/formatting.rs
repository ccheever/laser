use std::path::Path;
use std::cell::Cell;
use contract_syntax::{fmt::*,parse_source_partial_raw};
use contract::CompileError;
fn main(){
    let path=Path::new("format/app.contract");
    std::fs::create_dir_all("format").unwrap();
    std::fs::write("format/styles.contract","style Card:\n  padding=12\nstyle Private:\n  padding=8\n").unwrap();
    let fixture=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/styles_rows.rs"));
    let fixture=fixture.split_once("fn contract_fmt_resolves_imported_styles_in_both_modes()").unwrap().1;
    let line=fixture.lines().find(|l|l.contains("let source = ")).unwrap();
    let source:String=serde_json::from_str(line.split_once(" = ").unwrap().1.trim_end_matches(';')).unwrap();
    for canonical in [false,true] {
        for text in [source.clone(),source.replace("Card as Banner","Crad as Banner"),
            source.replace("Banner]","Private]"),source.replace("styles.contract","missing.contract"),
            source.split_once("\n\n").unwrap().1.into(),"component App:\n  view:\n    text \"hi\"\n".into(),
            "component App\n  bad".into(),"".into()] {
            std::fs::write(path,&text).unwrap();
            let standalone:Result<_,CompileError>=if canonical{format_canonical(&text).map_err(Into::into)}else{format_checked(&text,|_|Ok(()))};
            let id=standalone.as_ref().err().map_or("",|e|e.id.as_str());
            let raw=parse_source_partial_raw(&text,0);
            let uses=raw.as_ref().map_or(0,|f|f.uses.len());
            let calls=Cell::new(0);
            let result=contract::format_source_at(path,&text,canonical,|_|{calls.set(calls.get()+1);Ok(())});
            let final_id=result.as_ref().err().map_or("",|e|e.id.as_str());
            println!("{canonical}\t{id}\t{}\t{uses}\t{final_id}\t{}\t{}",raw.is_ok(),calls.get(),serde_json::to_string(&result.as_ref().ok()).unwrap());
        }
    }
}

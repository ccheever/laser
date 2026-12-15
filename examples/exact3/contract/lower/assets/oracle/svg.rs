mod original;
fn hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn read(s:&str)->Result<original::Svg,String>{
    let r=original::read(s);
    match &r{
        Ok(v)=>println!("svg\t{}\t{}\t{}\t{}\t{}\t{}\t",hex(s),hex(&v.view_box),hex(&v.path),v.even_odd,hex(v.not_template.as_deref().unwrap_or("")),hex(&v.fix)),
        Err(e)=>println!("svg\t{}\t\t\tfalse\t\t\t{}",hex(s),hex(e)),
    }
    r
}
#[test]
fn edges(){
    for s in ["",
        "<svg viewBox='0 0 24 24'><title>home</title><path d='M0 0'/></svg>",
        "<svg viewBox='0 0 24 24'><desc>home</desc><metadata/><path d='M0 0'/></svg>",
        "<svg viewBox='0 0 1 1'><path fill='url(' d='M0'/></svg>",
        "<svg viewBox='0 0 1 1'><path fill='url' d='M0'/></svg>",
        "<svg viewBox='0 0 1 1'><path fill='RGBA' d='M0'/></svg>",
        "<svg viewBox='0 0 1 1'><path fill='hslA' d='M0'/></svg>",
        "<svg viewBox='0 0 1 1'><path style='fill-rule:evenodd!abcdefghi' d='M0'/></svg>","<svg/>","<svg width='1px' height='2px'><path d='M0'/></svg>",
        "<svg viewBox='0,1,2,3'><path d=' M+0,2 '/></svg>","<svg viewBox='0 invalid 1 2'/>",
        "<svg viewBox='0 0 2 2'/>","<svg viewBox='0 0 2 2'><path/></svg>",
        "<svg viewBox='0 0 1e2 0.5'><path style='fill:red!important;fill:blue' d='M0'/><path fill='red' d='M0'/></svg>",
        "<svg width='2' height='3'><g color='green'><path fill='currentColor' d='M1'/></g><path fill='green' d='M2'/></svg>"]{
        let _=read(s);
    }
}

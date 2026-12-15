fn module(tag:i32, source:&str) {
    println!("{}\t{}\t{}",tag,hex(source),hex(&emit_module_js(source)));
}
fn modules(){
    for (tag,src) in [HOST_CORE_MJS,CELL_GRAPH_MJS,CHART_MJS,MATH_MJS,DIAGRAM_MJS,SURFACE_HOST_MJS,WEBVIEW_BRIDGE_MJS,EXACT_STREAM_MJS].iter().enumerate(){
        module(tag as i32,src);
    }
    module(-1, SAMPLE);
    for s in ["","  //foo\r\n\n//","a b","a  b","a\tb  \r\n \u{3000}c","a b_ $ 4 5","'x \\' y' 3","z / a b /","/ x y /","x\n/ x y /","\u{85}δ €\u{a0}","a \0b","  \"a b\" \n \t"]{ module(-1,s); }
    for b in 0..=127u8 {
        let ch=b as char;
        module(-1,&format!("A {ch} a\n{ch}/ f $ /i\n{ch}"));
    }
}

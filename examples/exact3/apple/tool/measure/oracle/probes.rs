mod k { include!("abi/probes.rs"); }
mod catalogue {
    include!("catalogue.rs");
    use super::k;
    fn scan(symbols: &str, entry: &str) -> Scan {
        let original=rust_scan(symbols,entry);
        let mut stats=[0;7];
        let mut roots=vec![0; original.input_rows];
        assert!(k::at_measure_scan(symbols.as_bytes(),entry.as_bytes(),&mut stats,&mut roots).unwrap());
        let [rows, bytes, copied, visits, export, probes, count]=stats.map(|n|n as usize);
        assert_eq!((rows,bytes,copied,visits,export,probes,count),
            (original.input_rows,original.input_bytes,original.copied_bytes,original.rows,
            original.export as usize,original.probes,original.roots.len()));
        let names:Vec<_>=roots[..count].iter().map(|r|{
            let i=(r>>32) as usize;
            symbols[i..i+(*r as u32 as usize)].to_owned()
        }).collect();
        assert_eq!(names,original.roots);
        Scan {input_rows:rows,input_bytes:bytes,copied_bytes:copied,rows:visits,
            export:export!=0,probes,roots:names}
    }
    fn bounded(found: &Scan, rows: usize) -> bool {
        let k=k::at_measure_bounded(rows as u64,found.rows as u64,found.probes as u64,
            found.roots.len() as u64,found.copied_bytes as u64,found.input_bytes as u64).unwrap();
        assert_eq!(k,rust_bounded(found,rows));
        k
    }
    fn u32_formatter(s:&str)->bool {
        let k=k::at_measure_formatter(s.as_bytes()).unwrap();
        assert_eq!(k,rust_u32_formatter(s));
        k
    }
    #[test]
    fn probe_boundaries(){
        for s in ["","\n","_exact_session_create\r\n__SelectionTable\r\n",
            "__exact_session_create\nSelectionTable\r","from_slice_8contract","\n_8contract\n"] {
            let mut row=scan(s,"exact_session_create");
            let n=row.input_rows;
            assert!(bounded(&row,n));
            row.probes=6*n+1;
            assert!(!bounded(&row,n));
            row.probes=6*n;
            row.roots.resize(n+1,String::new());
            assert!(!bounded(&row,n));
            row.roots.truncate(n);
            row.copied_bytes=s.len()+1;
            assert!(!bounded(&row,n));
        }
        assert!(!k::at_measure_scan(b"x",b"x",&mut [0;7],&mut []).unwrap());
        assert!(!k::at_measure_scan(b"",b"x",&mut [0;6],&mut []).unwrap());
    }
}
mod input_check {
    include!("check.rs");
    fn input_roots(s:&str)->Vec<&'static str>{
        let mask=super::k::at_measure_inputs(s.as_bytes()).unwrap();
        let selected:Vec<_>=INPUT_ROOTS.iter().enumerate()
            .filter_map(|(i,&name)|(mask&(1<<i)!=0).then_some(name)).collect();
        assert_eq!(selected,rust_input_roots(s));
        selected
    }
    #[test]
    fn methods(){
        for s in ["","a::scroll_turn::{closure}","x::scroll_turn.1",
            "<fn()->A>::scroll_turn<T>","abc\r\nx::scroll_turn\r\n",
            "CoreEngine>::clock\ncollection_feedback\n::advance_steps","<>","x::scroll_turn::","x::scroll_turn\r"]{
            input_roots(s);
        }
    }
}

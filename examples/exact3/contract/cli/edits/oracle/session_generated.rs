use contract::{CompileError,edits::fixes_for_error};
use contract_syntax::Span;

fn main(){
    let limit=std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let id="type-legacy-record-copy";
    let missing="type-strings-missing";
    let ids=format!("{missing}{id}");
    let mut stack=[0;128];
    let mut edits=[0;8];
    let mut order=[0;2];
    let mut bytes=[0;128];
    let mut dst=[0;160];
    for i in 0..limit {
        let source=match i%4 {
            0=>format!("R(a, y={i},)"),
            1=>format!("R(f(π), y={i})"),
            2=>format!("R(a, y={i}"),
            _=>format!("R(a.b, y={i})"),
        };
        let err=CompileError{pass:"type",id:id.into(),message:String::new(),span:Span::at(1,1,2,0),file:None,related:Box::new([])};
        let fixes=fixes_for_error(&err,"app",&source);
        let mut expected=source.clone();
        let external=u32::from(i%7==0);
        if external==0 {
            for fix in &fixes {
                for r in &fix.files[0].replacements {
                    expected.replace_range(r.start..r.end,&r.text);
                }
            }
        }
        let request=i%3==0;
        let rows=[0,if request {20}else{0},0,0,0,0,20,23,external,1,1,2];
        let mut state=[0;2];
        let mut checked=|state:&mut [u32;2],dst:&mut [u8]|{
            cli_k::editor::cli_editor_checked(source.as_bytes(),ids.as_bytes(),&rows,state,
                &mut stack,&mut edits,&mut order,&mut bytes,dst).unwrap()
        };
        if request {
            assert_eq!(checked(&mut state,&mut dst),0);
            assert_eq!(state,[1,5]);
        }
        let n=checked(&mut state,&mut dst);
        assert_eq!(&dst[..usize::try_from(n).unwrap()],expected.as_bytes());
        assert_eq!(state,[u32::from(request),if fixes.is_empty()||external!=0 {0}else{3}]);
    }
    println!("checked={limit}");
}

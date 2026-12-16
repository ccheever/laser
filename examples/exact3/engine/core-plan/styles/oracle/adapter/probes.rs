// Explicit generated-ABI checks. They do not claim a call by a Cargo test.
fn main() {
    use exact_core::layout_seam::OwnerBlock;
    std::panic::set_hook(Box::new(|err| {
        eprintln!("{err}");
        std::process::exit(7);
    }));
    let name = std::env::args().nth(1).unwrap();
    let mut buf = [0;350];
    match name.as_str() {
        "cp_field_diagnostic" => {
            let len = ffi::cp_field_diagnostic(2,b"role",&mut buf).unwrap();
            assert_eq!(&buf[..len as usize],b"invalid role value; unset");
        }
        "cp_field_dialog" => {
            assert_eq!(ffi::cp_field_dialog(8,true,b"dialog").unwrap(),2);
            assert_eq!(ffi::cp_field_dialog(8,true,b"dialog ").unwrap(),1);
        }
        "cp_field_number" => {
            for n in [0.1f64,-0.,-1e300, f64::MIN_POSITIVE] {
                let len=ffi::cp_field_number(n.to_bits(), &mut buf).unwrap();
                assert_eq!(&buf[..len as usize],original::format_number(n).as_bytes());
            }
        }
        "cp_math_px" => {
            let text="calc(-2.5px)";
            let bytes=exact_core_plan::math_px(&exact_plan::Value::str(text),"calc(","px)",true).unwrap();
            assert_eq!(ffi::cp_math_px(text.as_bytes(),b"calc(",b"px)",true).unwrap(),u64::from_le_bytes(bytes));
        }
        "cp_session_port_observation" => {
            for cover in [false,true] {
                let owner=OwnerBlock::from_points(120.,90.,[2.,3.,4.,5.],cover).unwrap();
                let [top,right,bottom,left]=owner.band.map(i64::from);
                let (w,h)=(i64::from(owner.size.width),i64::from(owner.size.height));
                for shift in [-500,-1,0,1,500] {
                    let (x,y,width,height)=(left+shift,top-shift,w-left-right,h-top-bottom);
                    let gaps=[y,w-x-width,h-y-height,x];
                    let mut result=[-1;9];
                    assert!(ffi::cp_session_port_observation(&gaps,&owner.band,cover,false,&mut result).unwrap());
                    assert_eq!(result[..4],owner.overlap(x,y,width,height).map(i64::from));
                    assert_eq!(result[4..8],if shift==0 && !cover {owner.band.map(i64::from)} else {[0;4]});
                    assert_eq!(result[8],(gaps[2]-result[6]).max(0));
                    assert!(ffi::cp_session_port_observation(&gaps,&owner.band,cover,true,&mut result).unwrap());
                    assert_eq!(result,[0,0,0,0,0,0,0,0,i64::MAX]);
                }
            }
        }
        "cp_session_relink_columns" => {
            let mut current=[5];
            assert!(ffi::cp_session_relink_columns(true,2,&mut current).unwrap());
            assert_eq!(current,[2]);
        }
        "cp_styles_column_units" => {
            for width in [0u32,1,33554431,33554432,u32::MAX] {
                assert_eq!(ffi::cp_styles_column_units(width).unwrap(),i32::try_from(width.saturating_mul(64)).unwrap_or(i32::MAX));
            }
        }
        "cp_styles_fit_content" => {
            for text in ["fit-content","x,fit-content","x fit-content2"] {
                let found=text.split(|c:char|c==','||c.is_ascii_whitespace()).any(|s|s=="fit-content");
                assert_eq!(ffi::cp_styles_fit_content(text.as_bytes()).unwrap(),found);
            }
        }
        "cp_styles_pane_apply" => {
            let mut saved=[0;8];
            let mut values=[0;8];
            assert_eq!(ffi::cp_styles_pane_apply(&[0;8],&[1;8],&[5;8],&mut saved,&mut values).unwrap(),255);
            assert_eq!(saved,[5;8]);
            assert_eq!(ffi::cp_styles_pane_apply(&[1;8],&[0;8],&[1;8],&mut saved,&mut values).unwrap(),255);
            assert_eq!(values,[5;8]);
        }
        "cp_styles_translate_parts" => {
            let mut dst=[0;5];
            for word in ["2px 5% -3px", "-0px", "1% 2% 3%", "bad"] {
                let expected=original::parse_translate_parts_open(word)
                    .map(|(xy,p,z)| [xy[0],xy[1],p[0],p[1],z].map(f32::to_bits));
                let ok=ffi::cp_styles_translate_parts(word.as_bytes(),&mut dst).unwrap();
                assert_eq!(ok.then_some(dst),expected);
            }
        }
        "cp_styles_stack" => {
            let p=plan("sans-serif",6);
            for text in ["sans-serif","ui-rounded","bad"] {
                let index=original::font_family_stack(&p,text).map_or(u32::MAX,u32::from);
                assert_eq!(ffi::cp_styles_stack(text.as_bytes(),b"",&[],&[1,2,3,4,5,6,7,8],&[0,1,2,3,4,5,6,7]).unwrap(),index);
            }
        }
        _ => panic!("missing ABI control {name}"),
    }
}

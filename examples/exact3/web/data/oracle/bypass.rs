// Each check below must pass with the linked K and fail with the named
// entry returning its Rust default before it enters the native ABI.
include!(env!("PROBED_BINDINGS"));
use ffi as k;
use std::sync::atomic::{AtomicUsize, Ordering};
static SKIP:AtomicUsize=AtomicUsize::new(0);

static PATH:AtomicUsize=AtomicUsize::new(0);
fn forward<T>(value:T,entry:usize)->T {
    assert_eq!(PATH.swap(entry+1000,Ordering::SeqCst),entry);
    value
}
fn main(){
    let mut number=0;
    macro_rules! probe {
        ($name:ident($($arg:expr),*) == $want:expr) => {{
            number+=1;
            SKIP.store(0,Ordering::SeqCst);
            assert_eq!(k::$name($($arg),*).unwrap(),$want,"control {}",stringify!($name));
            assert_eq!(PATH.load(Ordering::SeqCst),number+1000);
            SKIP.store(number,Ordering::SeqCst);
            assert_ne!(k::$name($($arg),*).unwrap(),$want,"bypass {}",stringify!($name));
            SKIP.store(number+1000,Ordering::SeqCst);
            assert_ne!(k::$name($($arg),*).unwrap(),$want,"replacement {}",stringify!($name));
            for (edit,receipt) in [(2000,0),(3000,number)] {
                PATH.store(0,Ordering::SeqCst);
                SKIP.store(number+edit,Ordering::SeqCst);
                let actual=k::$name($($arg),*).unwrap();
                assert_eq!(actual,$want);
                assert_eq!(PATH.load(Ordering::SeqCst),receipt);
                assert_ne!(receipt,number+1000,"unnoticed equal answer {}",stringify!($name));
            }
            println!("{}",stringify!($name));
        }}
    }
    probe!(web_data_count_read(b"x",b"") == -1);
    probe!(web_data_count_run(97,b"a") == 0x100000001);
    probe!(web_data_query_status(b"a",b"b",1,true,3) == 1);
    probe!(web_data_literal_owners(b"x",b"xy",&[1,1]) == 1);
    probe!(web_data_literal_signature(true,false,1) == 3);
    probe!(web_data_literal_argument(true,16777217) == 6);
    probe!(web_data_literal_reads(&[42]) == 7);
    probe!(web_data_literal_reason(1,&mut []) == -1);
    probe!(web_data_literal_carrier(7) == true);
    probe!(web_data_app_source(b"x",false,false) == true);
    probe!(web_data_fixed(false,false,false,false,0,0) == true);
    probe!(web_data_specialize(1,false,0,1024) == 2);
    probe!(web_data_reads(&[8],&mut []) == -2);
    probe!(web_active_resource_inputs(&[0,0,1,0,0,0,0],&[9],&[],&mut [0]) == 1);
    probe!(web_rust_bake_entry_new(&[],&[],&[],&[],&[],&[],&[],&[],&mut [0;2]) == 1);
    probe!(web_rust_bake_entry_evaluate(b"x",&[6,0,0,0,0],&mut [0;16]) == 16);
    probe!(web_data_lookup(&[1,0,0,0,98],b"b") == 1);
    probe!(web_data_remember(b"a",&mut [0;5],0) == 5);
    probe!(web_data_catalog(b"x",&[0,1,1],1,&mut [0;3]) == 3);
    probe!(web_data_type_id(b"x",&[0,1,5],b"x") == 5);
    probe!(web_data_answer_store(&[1,1],0,0,&mut [0;6],&mut [0]) == 1);
    probe!(web_data_answer_get(&[2,0,0,0,1,1],1,&mut [0;2]) == 1);
    probe!(web_data_orders(&[],&[],&[],&[],0,&mut [0;2]) == 3);
    probe!(web_data_conforms(&[1,1],0,&[1,u32::MAX,0,0,0],&[],&[]) == 1);
    probe!(web_data_answer_target(true,0,&[1]) == true);
    probe!(web_rust_bake_entry_fold(&[1],&[0],&[0,42,0],0,0,0,&mut [0],&mut [42,0,0,0,0]) == 4);
    probe!(web_data_begin(1,7,&mut [0;3]) == 7);
    probe!(web_data_complete(1,1,4,true,false,&mut [1,1,4]) == 5);
    probe!(web_data_type_plan(true) == 1);
    probe!(web_data_type_sources(b"x",&[0,1,0],&mut [0]) == 1);
    probe!(web_data_types_check(false,false,false,false) == 1);
    probe!(web_data_type_message(4,b"x",&mut [0]) == 1);
    probe!(web_data_file(b"x",&mut [0]) == 1);
    probe!(web_data_location(&[255],1,1,&mut [0;3]) == 2);
    probe!(web_data_evaluator(true,false,false) == 1);
    probe!(web_data_report(0,b"x",b"",b"",b"",&[0;4],&mut [0;18],&mut [0;202]) == 202);
    probe!(web_data_protocol_message(true,b"x",&mut []) == -1);
    probe!(web_data_rust_specialize(b"x",true,true,&mut [],&mut [0]) == 1);
    probe!(web_data_refusal(b"{}",&mut [0;2],&mut [0;2],&mut [0;6]) == 2);
    probe!(web_data_forbidden(b"Date",true) == true);
    probe!(web_data_enabled(1,0) == true);
    probe!(web_data_read_module(262144) == true);
    probe!(web_data_module_limit() == 262145);
    probe!(web_data_module_mode(false,2) == 1);
    probe!(web_data_module_path(true,false,true) == 2);
    probe!(web_data_import(b"./x",false,b"") == 3);
    probe!(web_data_apply_edits(b"x",b"", &[],&mut [0]) == 1);
    probe!(web_data_wire_route_gates(b"x",false,&mut [0]) == 1);
    probe!(web_data_wire(b"x",false,false,false,false,false,&mut [0],&mut [0]) == 1);
    probe!(web_data_runtime(b"x",b"",&[],0,false,false,false,false,&mut []) == -1);
    probe!(web_data_encode_arg(&[],&[],b"",0,b"x",0,false,&mut [],&mut []) == -1);
    probe!(web_data_resource_row(b"x",b"1",b"[]",b"",b"",false,false,false,false,&mut []) == -1);
    probe!(web_data_files(&[],&[0;8],&mut [0;8]) == 8);
    probe!(web_data_prepare(b"x",&[1],false,&mut [0;12]) == 12);
    probe!(web_data_asset_path(b"012345abcdef",false,0,&mut [0;32]) == 27);
    probe!(web_data_page_calls(b"xx",&[0,1,1,1],1) == 1);
    probe!(web_data_admit_resources(b"xx",&[0,1,1,1],1,&mut [0]) == 1);
    probe!(web_baked_mark(&[],&[0],&[],&[],&[],&mut []) == -1);
    probe!(web_baked_guard(2,0,&mut []) == -1);
    probe!(web_list_maximum(4,0,&[0,u32::MAX,0,0,0],&[],b"",b"x",b"", &mut [0],&mut [0]) == 1);
}

fn main(){
    controls::lc_diff();
    controls::trees();
    std::panic::set_hook(Box::new(|_|{}));
    for name in ["zero-over-zero","positive-over-zero","negative-over-zero","percentage-indeterminate","negative-zero-divisor","","positive-over-zero!","zero-over-zer","☃"]{
        let value=std::panic::catch_unwind(||controls::displacement(name)).unwrap_or_else(|e|{
            assert_eq!(e.downcast_ref::<String>().unwrap(),&format!("unknown displacement {name}"));
            i32::MIN
        });
        println!("{}",serde_json::json!(["calc",name,value]));
    }
    controls::margin_names();
}

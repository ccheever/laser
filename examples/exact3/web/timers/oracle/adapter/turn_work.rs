use crate::{timer_common::output,timer_k as k};
pub(crate) fn instrument(src:&str)->Result<String,String>{
    output(|d,s|k::web_turn_work_emit(0,src.as_bytes(),d,s))
}
pub(crate) fn number(src:&str)->Result<String,String>{
    output(|d,s|k::web_turn_work_emit(1,src.as_bytes(),d,s))
}
pub(crate) fn rows(src:&str)->Result<String,String>{
    output(|d,s|k::web_turn_work_emit(2,src.as_bytes(),d,s))
}

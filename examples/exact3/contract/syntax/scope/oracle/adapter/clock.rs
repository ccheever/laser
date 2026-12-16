use crate::{File, SyntaxError};
use std::collections::HashMap;
/// Resolve the file's own clocks.
pub fn resolve_clock_timelines(file: &mut File) -> Result<(), SyntaxError> {
    crate::sc_bridge::clocks(file,None)
}
/// Resolve clocks visible through a caller-supplied scope.
pub fn resolve_clock_timelines_in(file: &mut File,names:&HashMap<String,String>)->Result<(),SyntaxError>{
    crate::sc_bridge::clocks(file,Some(names))
}
#[cfg(test)]
use crate::{Expr,Node};

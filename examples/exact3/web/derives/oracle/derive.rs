// Drive the original validation epilogue with the same rank, edit and
// invocation rows as the K boundary. Order differs from authored ids.
use std::collections::{BTreeMap,BTreeSet};
struct Settings { development: bool }
struct Fixture { facts: Settings }
fn validators(plan:&Fixture,ids:&[usize],eager:Vec<usize>,ranges:BTreeMap<usize,Vec<usize>>,mut boot:String,boot_ranges:bool)->Result<(String,String,String),String>{

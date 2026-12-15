cli="bin/exact_tui_build.rs"
rust="""
use std::{path::{Path,PathBuf},io::{self, Read}};
struct Stream;
impl Read for Stream {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize>{Err(io::ErrorKind::WouldBlock.into())}
}
struct Reader {stream: Stream, closed: bool, read_buf: Vec<u8>}
type ControlMsg=Vec<u8>;
fn decode_frame(body:&[u8])->Result<Vec<u8>,String>{Ok(body.to_vec())}
""" + part("ipc.rs","pub const MAX_FRAME_BYTES:", "\n") + """
impl Reader {
""" + part("ipc.rs","    pub fn poll_read(") + """
fn header(body:&[u8])->Result<usize,String>{
""" + part("ipc.rs","    if body.len() < 4 {","    let header: WireHeader") + """
Ok(4+hdr_len)
}
""" + part("supervisor.rs","fn should_skip_dir_name(", "fn walk_ts_dir(") + part(cli,"fn parse_embed_spec(","fn parse_args(") + """
fn validation(dev_mode:bool,output:Option<()>,positional:&[()],kernels:&[()],watch:bool)->Result<(),String>{
""" + part(cli,"    if positional.len() != 2 {","    Ok(BuildOpts {") + """
Ok(())
}
"""
generated=True
faults=[("n>33554432","n>=33554432"),("n+4>as_u64","n+4>=as_u64"),("raw[0]==35","raw[0]==36"),("c: 61","c: 62"),("count!=2","count==2")]

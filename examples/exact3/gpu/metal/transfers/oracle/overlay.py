from pathlib import Path
from overlay_tools import binding, section, replace, controls


def overlay(tree):
    p=tree/"metal/src/transfer.rs"
    replace(p,"struct Belt(BTreeMap", "struct Belt(pub(super) BTreeMap")
    replace(p,"struct Bucket {", "pub(super) struct Bucket {")
    replace(p,"    free: Vec<Chunk>,", "    pub(super) free: Vec<Chunk>,")
    replace(p,"struct Chunk {\n    buffer:", "struct Chunk {\n    pub(super) buffer:")
    section(p,"    fn reserve(\n", "    pub fn encode(", "")
    section(p,"    pub fn submitted(", "    #[cfg(debug_assertions)]","")
    section(p,"    pub fn recycle(", "#[derive(Clone)]","}\n"+binding("transfers")+
            Path("transfers/oracle/adapter/belt.rs").read_text())
    section(p,"                    let pitch = row.next_multiple_of(256);","                        for y in 0..count {",
            """                    let data=arena(frame,*bytes)?;
                    let total=t.desc.format.block_rows(rect.height) as u64;
                    let block_rows=total as usize;
                    let mut first=0usize;
                    let mut run=[0;5];
                    while gm_transfers::gm_transfers_run(row as u64,bh as u64,rect.height as u64,total,first as u64,&mut run).unwrap(){
                        let (pitch,count)=(run[0] as usize,run[1] as usize);
                        let (buffer,offset)=self.reserve(device,run[2] as usize,256)?;""")
    section(p,"                        let y_off = (first * bh as usize)", "                        ffi::TextureCopy {",
            """                        first+=count;
                        let (y_off,h_px)=(run[3] as u32,run[4] as u32);""")


def bypass(tree,cargo,run):
    return controls(tree,cargo,run,"transfers",[
        ("transfer.rs","        let mut b = [self.free.len()", "        return false;", "lib","larger_steady_uploads_reuse_completed_chunks"),
        ("transfer.rs","        let last = self.chunks.last();", '        return Err("skip reservation".into());',"parity","parity_packed_buffer_uploads_and_steady_belt"),
        ("transfer.rs","                    while gm_transfers::gm_transfers_run", '                    return Err("skip upload".into());',"parity","texture_upload_spans_two_staging_runs_with_padding")])

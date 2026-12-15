def install_faults(body,here,read,write):
    f=read("faults")
    f=f[:f.index("/// Session-scoped")]+f[f.index("/// Resolved source"):]
    f=f[:f.index("/// Resolves a compact")]+f[f.index("/// Opt-in 1.0"):]
    f=f.split("/// Bounded opt-in")[0]
    f=body(f,"    pub fn ibex_key(",'''
        let mut dst=[0;21];
        let n=k::del_ibex(module_id,offset,&mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()''')
    packet=(here/"fault_packet.rs").read_text().replace("use exact_delivery::","use super::")
    write("faults",f+"\nmod packet {"+packet+"}\n"+(here/"faults.rs").read_text())

from pathlib import Path
here=Path(__file__).parent

def observers(src):
    path=src/"observe.rs"
    s=path.read_text().split("#[derive(Clone, Copy)]\nstruct Clock")[0]
    path.write_text(s+(here/"clock.rs").read_text())
    path=src/"observe/write.rs"
    s=path.read_text().split("thread_local! {")[0]
    path.write_text(s+(here/"recording.rs").read_text())


def change_observe(src,forward,replace):
    observers(src)
    path=src/"format.rs"
    s=path.read_text()
    start=s.index('let _span=scalar_span(bytes.len());\n            let start=out.len();')
    s=s[:start]+"""{
                #[cfg(all(unix,any(target_arch="aarch64",target_arch="x86_64")))]
                if k::sw_observe_instructions(bytes.len() as u64,native::available().is_some()).unwrap(){
                    assert!(native::extend(self,out,bytes));
                    return
                }
            }
            #[cfg(feature="observe")]
            """+s[start:]
    s=s.replace('sum.0=!k::sw_wide_update(tables.as_flattened(),!sum.0,bytes).unwrap();', '''let split=k::sw_crc_prefix(bytes.len() as u64).unwrap() as usize;
        sum.0=!k::sw_wide_update(tables.as_flattened(),!sum.0,&bytes[..split]).unwrap();''').replace('drop(span);','drop(span);\n        sum.update(&bytes[split..]);')
    path.write_text(s.replace('work(1, bytes.len() / 16 * 16)', 'work(1, k::sw_crc_prefix(bytes.len() as u64).unwrap() as usize)'))

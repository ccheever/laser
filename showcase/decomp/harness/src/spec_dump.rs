// [inferred] Transport for the independent Lean specification. No expected
// decisions come from that specification; each arm writes its own full result.
use crate::{Arm, run};
use std::{
    fs::{self, File},
    io::{BufWriter, Seek, SeekFrom, Write},
    path::Path,
};

pub struct Dump {
    cases: BufWriter<File>,
    labels: BufWriter<File>,
    arms: Vec<(Arm, BufWriter<File>)>,
}
impl Dump {
    pub fn new(directory: &str) -> Result<Self, String> {
        fs::create_dir_all(directory).map_err(|e| e.to_string())?;
        let path = Path::new(directory);
        let create = |name: &str| {
            File::create(path.join(name))
                .map(BufWriter::new)
                .map_err(|e| e.to_string())
        };
        let mut cases = create("cases.bin")?;
        cases
            .write_all(&0u64.to_le_bytes())
            .map_err(|e| e.to_string())?;
        Ok(Self {
            cases,
            labels: create("labels.txt")?,
            arms: [Arm::Rust, Arm::Words, Arm::Safe]
                .into_iter()
                .map(|arm| create(&format!("{}.bin", arm.name())).map(|f| (arm, f)))
                .collect::<Result<_, _>>()?,
        })
    }
    pub fn one(&mut self, src: &[u8], cap: usize, label: &str) -> Result<(), String> {
        let mut write = || -> std::io::Result<()> {
            self.cases.write_all(&(cap as u64).to_le_bytes())?;
            self.cases.write_all(&(src.len() as u64).to_le_bytes())?;
            self.cases.write_all(src)?;
            writeln!(self.labels, "{label}")?;
            for (arm, file) in &mut self.arms {
                let mut out = vec![0xa5; cap];
                let n = run(*arm, src, &mut out, 0);
                file.write_all(&[u8::from(n >= 0)])?;
                file.write_all(&(n.max(0) as u64).to_le_bytes())?;
                if n >= 0 {
                    file.write_all(&out[..n as usize])?;
                }
            }
            Ok(())
        };
        write().map_err(|e| e.to_string())
    }
    pub fn finish(mut self, count: usize) -> Result<(), String> {
        self.cases
            .seek(SeekFrom::Start(0))
            .map_err(|e| e.to_string())?;
        self.cases
            .write_all(&(count as u64).to_le_bytes())
            .map_err(|e| e.to_string())?;
        self.cases.flush().map_err(|e| e.to_string())?;
        self.labels.flush().map_err(|e| e.to_string())?;
        for (_, file) in &mut self.arms {
            file.flush().map_err(|e| e.to_string())?;
        }
        println!("{{\"exported_cases\":{count},\"arms\":[\"a-rust\",\"d-words\",\"b-safe\"]}}");
        Ok(())
    }
}

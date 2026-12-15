use cases::*;
use exact_location as stock;
use std::fs::File;
use std::io::{BufWriter, Write};
include!(concat!(env!("S"), "/generator.rs"));
include!(concat!(env!("S"), "/draw.rs"));
include!(concat!(env!("S"), "/notes.rs"));
include!(concat!(env!("LOC_ORACLE"), "/fixtures.rs"));

include!(concat!(env!("LOC_ORACLE"), "/audit.rs"));

include!(concat!(env!("LOC_ORACLE"), "/round2.rs"));

include!(concat!(env!("LOC_ORACLE"), "/round3.rs"));

struct Vectors {
    file: BufWriter<File>,
    n: usize,
}
impl Vectors {
    fn save(
        &mut self,
        op: u32,
        s: &[u8],
        key: &str,
        cfg: &str,
        status: u32,
        code: u32,
        value: &[u8],
        fix: &str,
    ) {
        for word in [op, status, code] {
            self.file.write_all(&word.to_le_bytes()).unwrap();
        }
        for b in [s, key.as_bytes(), cfg.as_bytes(), value, fix.as_bytes()] {
            self.file
                .write_all(&u32::try_from(b.len()).unwrap().to_le_bytes())
                .unwrap();
            self.file.write_all(b).unwrap();
        }
        self.n += 1;
    }
    fn text(
        &mut self,
        op: u32,
        s: &str,
        key: &str,
        cfg: &str,
        status: u32,
        r: Result<String, Refusal>,
    ) {
        match r {
            Ok(v) => self.save(op, s.as_bytes(), key, cfg, status, 0, v.as_bytes(), ""),
            Err(e) => self.save(
                op,
                s.as_bytes(),
                key,
                cfg,
                0,
                e.reason as u32 + 1,
                e.detail.as_bytes(),
                e.fix,
            ),
        }
    }
    fn binary(&mut self, op: u32, s: &[u8], cfg: &str, r: Result<Vec<u8>, Refusal>) {
        match r {
            Ok(v) => self.save(op, s, "", cfg, 0, 0, &v, ""),
            Err(e) => self.save(
                op,
                s,
                "",
                cfg,
                0,
                e.reason as u32 + 1,
                e.detail.as_bytes(),
                e.fix,
            ),
        }
    }
    fn optional(&mut self, op: u32, s: &str, key: &str, cfg: &str, v: Option<String>) {
        self.save(
            op,
            s.as_bytes(),
            key,
            cfg,
            0,
            if v.is_none() { 12 } else { 0 },
            v.unwrap_or_default().as_bytes(),
            "",
        );
    }
    fn round(&mut self, table: &Routes, v: &Location) {
        let cfg = config(table);
        let url = table.url_with_fragment(v).unwrap();
        let raw = url.as_bytes();
        self.text(
            43,
            &url,
            "",
            &cfg,
            0,
            Ok(owners::measure(table, v).to_string()),
        );
        let bytes = v.serialize(table).unwrap();
        self.binary(15, raw, &cfg, Ok(bytes.clone()));
        self.binary(
            16,
            &bytes,
            &cfg,
            table
                .restore(&bytes)
                .and_then(|x| table.url_with_fragment(&x))
                .map(String::into_bytes),
        );
        self.binary(
            17,
            &bytes,
            &cfg,
            table.restore(&bytes).and_then(|x| x.serialize(table)),
        );
        for (i, width) in [Width::Phone, Width::Wide].into_iter().enumerate() {
            for (j, p) in [table.project(v, width), table.cold_back(v, width)]
                .into_iter()
                .enumerate()
            {
                self.binary(
                    19 + i as u32 + 2 * j as u32,
                    raw,
                    &cfg,
                    p.map(|p| trace(table, p)),
                );
            }
        }
    }
    fn parse(&mut self, op: u32, t: &Routes, c: &dyn Spelling, url: &str) {
        let result = c.parse(t, url).and_then(|v| c.encode(t, &v));
        self.text(op, url, "", &config(t), 0, result);
    }
}

fn main() {
    let mut v = Vectors {
        file: BufWriter::new(File::create(std::env::args().nth(1).unwrap()).unwrap()),
        n: 0,
    };
    fallback_matrix(&mut v);
    storage_edges(&mut v);
    projection_edges(&mut v);
    refusal_edges(&mut v);
    sweep_edges(&mut v);
    std::fs::write(std::path::Path::new(env!("S")).join("round2-count"), v.n.to_string()).unwrap();
    round3(&mut v);
    std::fs::write(std::path::Path::new(env!("S")).join("round3-count"), v.n.to_string()).unwrap();
    loan_probes();
    browsers(&mut v);
    browser_edges(&mut v);
    redirect_edges(&mut v);
    model_edges(&mut v);
    fixtures(&mut v);
    declarations(&mut v);
    typed_cases(&mut v);
    alternatives(&mut v);
    regressions(&mut v);
    indexes(&mut v);
    v.file.flush().unwrap();
    println!("{} vectors harvested", v.n);
}

use super::art_abi::*;
use crate::process::Output;

pub(crate) struct Step {
    pub(crate) joined: Option<String>,
    pub(crate) assignments: Vec<String>,
    pub(crate) words: Vec<String>,
}

pub(super) fn grow(n: usize) -> usize {
    assert!(n < u32::MAX as usize);
    n.saturating_mul(2).min(u32::MAX as usize)
}

pub(super) fn unpack(data: &[u8], t: u64) -> &str {
    let at = (t >> 32) as usize;
    std::str::from_utf8(&data[at..at + t as u32 as usize]).unwrap()
}

pub(crate) fn steps(line: &str) -> Option<Vec<Step>> {
    let mut n = line.len().max(16);
    loop {
        let mut data = vec![0; n];
        let mut rows = vec![0; n];
        let size = lo_artifacts_steps(line.as_bytes(), &mut data, &mut rows).unwrap();
        if size == u64::MAX {
            return None;
        }
        if size == u64::MAX - 1 {
            n = grow(n);
            continue;
        }
        let word = |t| unpack(&data, t).to_owned();
        let mut view = rows[..(size >> 32) as usize].iter().copied();
        let mut result = vec![];
        while let Some(join) = view.next() {
            let a = view.next().unwrap() as usize;
            let w = view.next().unwrap() as usize;
            result.push(Step {
                joined: (join != u64::MAX).then(|| word(join)),
                assignments: view.by_ref().take(a).map(word).collect(),
                words: view.by_ref().take(w).map(word).collect(),
            });
        }
        return Some(result);
    }
}

#[derive(Default)]
pub(crate) struct Targets(Vec<u8>);

impl Targets {
    pub(crate) fn new<'a>(packages: impl IntoIterator<Item = (&'a str, &'a [crate::units::Target])>) -> Self {
        let mut targets = Self::default();
        targets.add("Cargo.toml", packages);
        targets
    }

    fn word(&mut self, s:&str) {
        self.0.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
        self.0.extend_from_slice(s.as_bytes());
    }

    pub(crate) fn add<'a>(&mut self, manifest: &str,
                          packages: impl IntoIterator<Item = (&'a str, &'a [crate::units::Target])>) {
        for (directory, package) in packages {
            self.word(manifest);
            self.word(directory);
            self.0.extend_from_slice(&u32::try_from(package.len()).unwrap().to_le_bytes());
            for target in package {
                self.word(&target.src_path);
                self.word(&target.name);
                self.0.push(u8::from(target.test));
                self.0.extend_from_slice(&u32::try_from(target.kind.len()).unwrap().to_le_bytes());
                for k in &target.kind {self.word(k)}
            }
        }
    }
}

pub(crate) fn needs_test_evidence(text: &str) -> bool {
    let mut n=text.len().max(16);
    loop {
        let result=lo_artifacts_evidence(text.as_bytes(),&[],true,&[],&[],&mut vec![0;n],&mut vec![0;n]).unwrap();
        if result==4 { n=grow(n); continue }
        assert!(result<4);
        return result&1!=0
    }
}

pub(crate) fn refuse_empty_tests(text: &str, output: &mut Output, blocking: bool, targets: &Targets) {
    let mut row=super::artifact_output(output,0);
    let mut n=text.len().max(32);
    loop {
        let mut suffix=[0;256];
        let used=lo_artifacts_publish(text.as_bytes(),output.log.as_bytes(),&targets.0,blocking,
            &mut row,&mut suffix,&mut vec![0;n],&mut vec![0;n],&mut vec![0;targets.0.len()/2]).unwrap();
        if used==4 { n=grow(n); continue }
        assert_ne!(used,5);
        output.success=row[0]!=0;
        if used!=0 {output.code=Some(row[2] as i32)}
        output.log.push_str(std::str::from_utf8(&suffix[..used as usize]).unwrap());
        return;
    }
}

pub(crate) fn libtest_count(log: &str) -> u64 {
    match lo_artifacts_count(log.as_bytes(), true) {
        Err(LaserError::OverflowTrap) => {
            let _overflow = std::hint::black_box(u64::MAX) + 1;
            lo_artifacts_count(log.as_bytes(), false).unwrap()
        }
        value => value.unwrap(),
    }
}

pub(crate) fn chained_bun_steps(line: &str) -> Option<Vec<String>> {
    let mut n = line.len().max(16);
    loop {
        let mut dst = vec![0; n];
        let mut ends = vec![0; n];
        let count = lo_artifacts_chain(line.as_bytes(), &mut vec![0;n], &mut vec![0;n],
                                       &mut dst, &mut ends).unwrap();
        match count {
            0 => return None,
            u32::MAX => n = grow(n),
            _ => {
                let mut start = 0;
                return Some(ends[..count as usize].iter().map(|&end| {
                    let part = String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
                    start = end as usize;
                    part
                }).collect());
            }
        }
    }
}

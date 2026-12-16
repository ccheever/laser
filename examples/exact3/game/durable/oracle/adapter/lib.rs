#[link(name = "gdur", kind = "static")]
extern "C" {
    fn laser_gdur_code_index(status: u32, out: &mut u32) -> u32;
    fn laser_gdur_valid_name(x: Input<u8>, out: &mut u32) -> u32;
    fn laser_gdur_action(
        m: Loan<u64>,
        data: Loan<u8>,
        op: u32,
        step: u32,
        index: u64,
        name: Input<u8>,
        v: Input<u8>,
        out: &mut u32,
    ) -> u32;
    fn laser_gdur_fetch(
        m: Input<u64>,
        data: Input<u8>,
        name: Input<u8>,
        dst: Loan<u8>,
        list: bool,
        out: &mut u64,
    ) -> u32;
    fn laser_gdur_inspect(data: Input<u8>, pos: u32, fields: Loan<u32>, ok: &mut bool) -> u32;
    fn laser_gdur_duplicate(
        m: Input<u64>,
        data: Input<u8>,
        n: Loan<u64>,
        dst: Loan<u8>,
        reopen: bool,
        out: &mut bool,
    ) -> u32;
    fn laser_gdur_format(tag: u32, size: u64, dst: Loan<u8>, table: bool, out: &mut u32) -> u32;
}
fn result(code: u32, size: usize) -> Result<(), Refusal> {
    match code {
        0 => Ok(()),
        1 => Err(Refusal::Name),
        2 => Err(Refusal::Unavailable),
        3 => Err(Refusal::Quota { size }),
        4 => Err(Refusal::Fault),
        _ => unreachable!(),
    }
}
pub fn valid_name(name: &str) -> Result<(), Refusal> {
    if name.len() > u32::MAX as usize {
        return Err(Refusal::Name);
    }
    let mut code = 0;
    assert_eq!(
        unsafe { laser_gdur_valid_name(input(name.as_bytes()), &mut code) },
        0
    );
    result(code, 0)
}
impl Refusal {
    fn tag(&self) -> u32 {
        match self {
            Self::Name => 1,
            Self::Unavailable => 2,
            Self::Quota { .. } => 3,
            Self::Fault => 4,
        }
    }
    pub fn code(&self) -> &'static str {
        let mut index = 0;
        assert_eq!(unsafe { laser_gdur_code_index(self.tag(), &mut index) }, 0);
        refusal::TABLE[index as usize].0
    }
}
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut dst = [0; 128];
        let mut n = 0;
        let size = if let Self::Quota { size } = self {
            *size as u64
        } else {
            0
        };
        assert_eq!(
            unsafe { laser_gdur_format(self.tag(), size, loan(&mut dst), false, &mut n) },
            0
        );
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
#[derive(Default)]
pub struct FaultStore {
    meta: [u64; 6],
    data: Backing,
}
// The formatter borrows K rows without re-sorting or copying blob data.
struct DurableRows<'a>(&'a [u8]);
impl fmt::Debug for DurableRows<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        let mut pos = 0;
        loop {
            let mut fields = [0; 3];
            let mut ok = false;
            assert_eq!(
                unsafe { laser_gdur_inspect(input(self.0), pos, loan(&mut fields), &mut ok) },
                0
            );
            if !ok {
                return list.finish();
            }
            let [key, value, end] = fields.map(|n| n as usize);
            let name = std::str::from_utf8(&self.0[key..value]).unwrap();
            list.entry(&(name, &self.0[value..end]));
            pos = fields[2];
        }
    }
}
impl fmt::Debug for FaultStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Step::*;
        let [used, stop, targeted, index, calls, _seed] = self.meta;
        let steps = [
            None,
            Some(ParentDirectoryFlush),
            Some(TemporaryWrite),
            Some(FileFlush),
            Some(Rename),
            Some(DirectoryFlush),
            Some(TransactionComplete),
            Some(Drop),
        ];
        let mut view = f.debug_struct("FaultStore");
        view.field("durable", &DurableRows(&self.data.bytes()[..used as usize]))
            .field("stop", &steps[stop as usize])
            .field("stop_on_call", &(targeted != 0).then_some(index as usize))
            .field("calls", &(calls as usize));
        #[cfg(debug_assertions)]
        {
            use Seeded::*;
            let seeds = [
                None,
                Some(WriteInPlace),
                Some(DoneAtWrite),
                Some(CommitButError),
            ];
            view.field("seeded", &seeds[_seed as usize]);
        }
        view.finish()
    }
}
impl Clone for FaultStore {
    fn clone(&self) -> Self {
        self.duplicate(false)
    }
}
impl FaultStore {
    fn duplicate(&self, reopen: bool) -> Self {
        let mut dst = Self {
            meta: [0; 6],
            data: Backing::default(),
        };
        dst.data
            .prepare(&self.meta, 0, 0, 0)
            .expect("clone allocation");
        let mut ok = false;
        assert_eq!(
            unsafe {
                laser_gdur_duplicate(
                    input(&self.meta),
                    input(self.data.bytes()),
                    loan(&mut dst.meta),
                    loan(dst.data.loans().0),
                    reopen,
                    &mut ok,
                )
            },
            0
        );
        assert!(ok);
        dst
    }
    fn action(
        &mut self,
        op: u32,
        step: u32,
        index: u64,
        name: &str,
        v: &[u8],
    ) -> Result<(), Refusal> {
        if let Err(code) = self.data.prepare(&self.meta, op, name.len(), v.len()) {
            return result(if code == 6 { 3 } else { code }, v.len());
        }
        let mut code = 0;
        assert_eq!(
            unsafe {
                laser_gdur_action(
                    loan(&mut self.meta),
                    loan(self.data.loans().0),
                    op,
                    step,
                    index,
                    input(name.as_bytes()),
                    input(v),
                    &mut code,
                )
            },
            0
        );
        result(code, v.len())
    }
    fn read(&self, name: &str, list: bool) -> Result<Option<Vec<u8>>, Refusal> {
        if name.len() > u32::MAX as usize {
            return Err(Refusal::Name);
        }
        // The immutable K read reports the exact output size on a short loan.
        let mut dst = Vec::new();
        loop {
            let mut answer = 0;
            assert_eq!(
                unsafe {
                    laser_gdur_fetch(
                        input(&self.meta),
                        input(self.data.bytes()),
                        input(name.as_bytes()),
                        loan(&mut dst),
                        list,
                        &mut answer,
                    )
                },
                0
            );
            let code = (answer >> 32) as u8 as u32;
            let size = answer as u32 as usize;
            if code == 3 && size > dst.len() {
                dst.resize(size, 0);
                continue;
            }
            result(code, size)?;
            dst.truncate(size);
            return Ok((answer >> 40 != 0).then_some(dst));
        }
    }
    pub fn stopping(mut self, step: Step) -> Self {
        self.action(4, step as u32 + 1, 0, "", &[]).unwrap();
        self
    }
    pub fn stopping_on_call(mut self, step: Step, index: usize) -> Self {
        self.action(5, step as u32 + 1, index as u64, "", &[])
            .unwrap();
        self
    }
    pub fn reopen(&self) -> Self {
        self.duplicate(true)
    }
    #[cfg(debug_assertions)]
    pub fn seeded(mut self, seed: Seeded) -> Self {
        self.action(6, seed as u32 + 1, 0, "", &[]).unwrap();
        self
    }
    pub fn put_page(&mut self, name: &str, bytes: &[u8]) -> Result<(), Refusal> {
        self.action(2, 0, 0, name, bytes)
    }
}
impl Store for FaultStore {
    fn put(&mut self, name: &str, bytes: &[u8]) -> Result<(), Refusal> {
        self.action(1, 0, 0, name, bytes)
    }
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, Refusal> {
        self.read(name, false)
    }
    fn drop(&mut self, name: &str) -> Result<(), Refusal> {
        self.action(3, 0, 0, name, &[])
    }
    fn names(&self) -> Result<Vec<String>, Refusal> {
        let bytes = self.read("", true)?.unwrap();
        let mut names = Vec::new();
        let mut rest = &bytes[..];
        while let Some((&n, tail)) = rest.split_first() {
            let (name, next) = tail.split_at(n as usize);
            names.push(String::from_utf8(name.to_vec()).unwrap());
            rest = next;
        }
        Ok(names)
    }
}

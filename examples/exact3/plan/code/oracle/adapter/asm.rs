use core::cell::RefCell;
use plan_code_k::host::Session;

impl Default for Asm {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(RefCell::new(session))
    }
}

impl core::fmt::Debug for Asm {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Asm")
            .field("position", &self.position())
            .finish_non_exhaustive()
    }
}

impl Asm {
    pub(crate) fn from_key(bytes: &[u8]) -> Self {
        let mut a = Self::default();
        assert!(a.0.get_mut().adopt(0, bytes).unwrap());
        a
    }
    pub fn new() -> Self {
        Self::default()
    }
    pub fn position(&self) -> u32 {
        self.0.borrow_mut().position(0).unwrap()
    }
    pub fn label(&mut self) -> Label {
        let id = self.0.get_mut().label(0).unwrap();
        assert_ne!(id, u32::MAX);
        Label(id as _)
    }
    pub fn place(&mut self, label: Label) -> &mut Self {
        assert!(self
            .0
            .get_mut()
            .place(0, label.0.try_into().unwrap())
            .unwrap());
        self
    }
    pub fn is_placed(&self, label: Label) -> bool {
        match self
            .0
            .borrow_mut()
            .placed(0, label.0.try_into().unwrap())
            .unwrap()
        {
            0 => false,
            1 => true,
            _ => panic!("invalid assembler label"),
        }
    }
    pub fn op(&mut self, op: Opcode, args: &[Arg]) -> &mut Self {
        let mut v = [(0, 0); 3];
        for (i, &arg) in args.iter().take(3).enumerate() {
            v[i] = match arg {
                Arg::U8(x) => (1, x as u64),
                Arg::U16(x) => (2, x as u64),
                Arg::U32(x) => (3, x as u64),
                Arg::F64(x) => (4, x.to_bits()),
                Arg::Str(x) => (5, x.0 as u64),
                Arg::Enum(x) => (6, x as u64),
                Arg::Idx(x) => (7, x as u64),
            };
        }
        let [a, b, c] = v;
        assert!(self
            .0
            .get_mut()
            .op(
                0,
                args.len().try_into().unwrap(),
                op as u8,
                a.0,
                b.0,
                c.0,
                a.1,
                b.1,
                c.1
            )
            .unwrap());
        self
    }
    pub fn simple(&mut self, op: Opcode) -> &mut Self {
        self.op(op, &[])
    }
    fn branch(&mut self, op: Opcode, label: Label) -> &mut Self {
        assert!(self
            .0
            .get_mut()
            .branch(0, op as u8, label.0.try_into().unwrap())
            .unwrap());
        self
    }
    pub fn jump(&mut self, label: Label) -> &mut Self {
        self.branch(Opcode::Jump, label)
    }
    pub fn jump_if_false(&mut self, label: Label) -> &mut Self {
        self.branch(Opcode::JumpIfFalse, label)
    }
    pub fn jump_if_none(&mut self, label: Label) -> &mut Self {
        self.branch(Opcode::JumpIfNone, label)
    }
    pub fn each_item(&mut self, op: Opcode, end: Label) -> &mut Self {
        assert!(self
            .0
            .get_mut()
            .each(0, op as u8, end.0.try_into().unwrap())
            .unwrap());
        self
    }
    pub fn finish(mut self) -> Vec<u8> {
        let mut dst = alloc::vec![0;self.position() as usize+1];
        assert!(self.0.get_mut().finish(0, &mut dst).unwrap());
        dst
    }
}

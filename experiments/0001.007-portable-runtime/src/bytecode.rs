use std::time::Instant;

#[derive(Clone)]
pub struct Instruction { pub op: u8, pub a: usize, pub b: usize, pub c: usize, pub imm: i32 }
#[derive(Clone)]
pub struct Program { pub version: u32, pub instructions: Vec<Instruction> }

impl Program {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 20 || &bytes[..4] != b"FBC1" { return Err("bad header".into()); }
        let word = |i| u32::from_le_bytes(bytes[i..i+4].try_into().unwrap());
        if word(4) != 1 || word(8) != 1 { return Err("schema/API".into()); }
        let count = word(16) as usize;
        if count > 10000 || bytes.len() != 20 + 8*count { return Err("length".into()); }
        let mut instructions = Vec::new();
        for part in bytes[20..].chunks_exact(8) {
            let ins = Instruction { op: part[0], a: part[1] as usize,
                b: part[2] as usize, c: part[3] as usize,
                imm: i32::from_le_bytes(part[4..8].try_into().unwrap()) };
            if ins.op > 13 || ins.a >= 32 || ins.b >= 32 || ins.c >= 32 {
                return Err("instruction/register".into());
            }
            if [8,9].contains(&ins.op) && (ins.imm < 0 || ins.imm as usize >= count) {
                return Err("jump".into());
            }
            instructions.push(ins);
        }
        if instructions.last().map(|i| i.op) != Some(13) { return Err("no final return".into()); }
        Ok(Self {version: word(12), instructions})
    }
    pub fn run(&self, seed: i32, n: i32, state: &mut [i32;64], calls: &mut u64) -> Result<i32,String> {
        let mut r = [0i32;32];
        r[0] = seed; r[1] = n;
        let mut pc = 0usize;
        let mut fuel = 2_000_000usize;
        loop {
            if fuel == 0 { return Err("fuel".into()); }
            fuel -= 1;
            let ins = self.instructions.get(pc).ok_or("pc")?;
            pc += 1;
            let (a,b,c) = (ins.a,ins.b,ins.c);
            match ins.op {
                0 => r[a] = ins.imm,
                1 => r[a] = r[b],
                2 => r[a] = r[b].checked_add(r[c]).ok_or("overflow")?,
                3 => r[a] = r[b].checked_mul(r[c]).ok_or("overflow")?,
                4 => r[a] = r[b] & r[c],
                5 => r[a] = r[b] ^ r[c],
                6 => r[a] = i32::from(r[b] < r[c]),
                7 => r[a] = i32::from(r[b] == r[c]),
                8 => pc = ins.imm as usize,
                9 => if r[a] == 0 { pc = ins.imm as usize },
                10 => r[a] = *state.get(r[b] as usize).ok_or("bounds")?,
                11 => *state.get_mut(r[a] as usize).ok_or("bounds")? = r[b],
                12 => { *calls += 1; r[a] = crate::capability(r[b],r[c]); }
                13 => return Ok(r[a]),
                _ => return Err("opcode".into()),
            }
        }
    }
}

pub fn adversarial(bytes: &[u8]) -> serde_json::Value {
    let start = Instant::now();
    let mut bad_magic = bytes.to_vec(); bad_magic[0] ^= 1;
    let mut bad_op = bytes.to_vec(); bad_op[20] = 255;
    let mut bad_reg = bytes.to_vec(); bad_reg[21] = 255;
    let mut bad_jump = bytes.to_vec(); bad_jump[20] = 8;
    bad_jump[24..28].copy_from_slice(&(-1i32).to_le_bytes());
    for b in [&bad_magic, &bad_op, &bad_reg, &bad_jump] { assert!(Program::parse(b).is_err()); }
    for len in 0..bytes.len() { assert!(Program::parse(&bytes[..len]).is_err()); }
    let make = |op| Program {version:1, instructions:vec![
        Instruction {op:0,a:2,b:0,c:0,imm:i32::MAX},
        Instruction {op:0,a:3,b:0,c:0,imm:2},
        Instruction {op,a:4,b:2,c:3,imm:0},
        Instruction {op:13,a:4,b:0,c:0,imm:0}]};
    for op in [2,3,10] { assert!(make(op).run(0,0,&mut [0;64],&mut 0).is_err()); }
    let mut store = make(11); store.instructions[2].a=2;
    assert!(store.run(0,0,&mut [0;64],&mut 0).is_err());
    serde_json::json!({"corrupt_magic_opcode_register_jump":true,
        "all_truncations_rejected":bytes.len(),"overflow_add_mul":true,
        "oob_load_store":true,"duration_ns":start.elapsed().as_nanos()})
}

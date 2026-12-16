use super::ty::Ty;
use super::{Env,Gen};
use crate::dt_ffi as k;

fn text(mut fill: impl FnMut(&mut [u8]) -> u32) -> String {
    let mut dst = vec![0;64];
    loop {
        let n = fill(&mut dst);
        if n == u32::MAX {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}

pub(crate) fn table() -> String {
    text(|dst| k::dt_gen_nav_table(dst).unwrap())
}

impl Gen<'_> {
    pub(crate) fn nav_derives(&mut self, decls: &mut String) -> Vec<(String,Ty)> {
        let mut out = Vec::new();
        let mut cursor = 0;
        let mut row = [0;5];
        loop {
            let line = text(|dst| k::dt_gen_nav_derive(&mut self.rng.0,&mut cursor,&mut row,dst).unwrap());
            if line.is_empty() { return out; }
            let name = &line[row[1] as usize..row[2] as usize];
            self.note_reads(name,&line[row[3] as usize..row[4] as usize]);
            let ty = match row[0] {
                0 => Ty::Num, 1 => Ty::Str, 2 => Ty::list(Ty::Str), _ => unreachable!(),
            };
            out.push((name.to_owned(),ty));
            decls.push_str(&line);
        }
    }

    pub(crate) fn nav_stmt(&mut self, env:&Env, pad:&str) -> String {
        let nav = self.readable("nav");
        let mut job = [0;8];
        let mut args = [String::new(),String::new()];
        loop {
            let request = k::dt_gen_nav_step(&mut self.rng.0,&mut job).unwrap();
            if request == 0 { break; }
            args[(request>>8) as usize] = match request & 255 {
                1 => self.num_lit(),
                2 => self.expr(env,&Ty::Num,1,false),
                3 => self.expr(env,&Ty::Str,1,false),
                _ => unreachable!(),
            };
        }
        text(|dst| k::dt_gen_nav_render(&job,pad.as_bytes(),nav.as_bytes(),
            args[0].as_bytes(),args[1].as_bytes(),dst).unwrap())
    }
}

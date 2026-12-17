//! @ref LLP 0049.004#revision — all operands precede the write.
//! No source local is used as expression scratch, even for its own RHS.
use super::*;

fn source(names: &Names, id: LocalId) -> Result<String> {
    names
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("unsupported scalar operand %{}", id.0))
}

impl Project<'_> {
    fn operand(&mut self, names: Option<&Names>, e: &PureExpr, bank: &mut Bank) -> Result<String> {
        if let PureExpr::Local(id, U64, ..) = e {
            return source(names.unwrap_or(&self.names), *id);
        }
        let tmp = format!("x{}", bank.take(0)?);
        self.expression(names, &tmp, e, *bank)?;
        Ok(tmp)
    }

    fn expression(
        &mut self,
        names: Option<&Names>,
        dst: &str,
        e: &PureExpr,
        mut bank: Bank,
    ) -> Result<()> {
        match e {
            PureExpr::Int(n, U64, ..) if (0..=65535).contains(n) => {
                self.emit(format!("mov {dst}, #{n}"));
            }
            PureExpr::Local(id, U64, ..) => {
                let from = source(names.unwrap_or(&self.names), *id)?;
                if from != dst {
                    let zero = bank.take(0)?;
                    self.emit(format!("mov x{zero}, #0"));
                    self.emit(format!("add {dst}, {from}, x{zero}"));
                }
            }
            PureExpr::Binary {
                lhs,
                rhs,
                op,
                ty: U64,
                ..
            } => {
                let opcode = match op {
                    BinOp::WrapAdd => "add",
                    BinOp::BitXor => "eor",
                    _ => return Err(format!("unsupported local placement operator {op:?}")),
                };
                let a = self.operand(names, lhs, &mut bank)?;
                let b = self.operand(names, rhs, &mut bank)?;
                self.emit(format!("{opcode} {dst}, {a}, {b}"));
            }
            _ => return Err("expected u64 local, 16-bit literal, +% or ^".into()),
        }
        Ok(())
    }

    pub(super) fn assignment(&mut self, dst: LocalId, e: &PureExpr) -> Result<()> {
        self.expression(None, &self.slot(dst)?, e, self.bank)
    }

    pub(super) fn helper(
        &mut self,
        dst: LocalId,
        callee: laser_ir::FnId,
        args: &[(ParamMode, PureExpr)],
    ) -> Result<()> {
        let f = self
            .module
            .functions
            .iter()
            .find(|f| f.id == callee)
            .ok_or("missing scalar helper")?;
        let [
            IrStmt::Return {
                value: Some(body), ..
            },
        ] = f.body.as_slice()
        else {
            return Err("expected a single-expression scalar helper".into());
        };
        if args.len() != f.params.len() {
            return Err("wrong helper arity".into());
        }
        let mut inputs = Names::new();
        let mut bank = self.bank;
        for (&formal, (mode, e)) in f.params.iter().zip(args) {
            let param = &f.locals[formal.0 as usize];
            if *mode != ParamMode::In || param.mode != ParamMode::In || param.ty != U64 {
                return Err("expected u64 helper inputs".into());
            }
            inputs.insert(formal, self.operand(None, e, &mut bank)?);
        }
        self.expression(Some(&inputs), &self.slot(dst)?, body, bank)
    }

    pub(super) fn finish(&mut self, e: &PureExpr) -> Result<()> {
        self.expression(None, &self.result.clone(), e, self.bank)?;
        self.emit("ret".into());
        Ok(())
    }

    pub(super) fn test(&mut self, cond: &PureExpr, dest: &str) -> Result<()> {
        if let PureExpr::Binary {
            op: BinOp::Eq,
            lhs,
            rhs,
            ..
        } = cond
            && matches!(**rhs, PureExpr::Int(0, U64, ..))
        {
            let mut bank = self.bank;
            let src = self.operand(None, lhs, &mut bank)?;
            self.emit(format!("cbz {src}, {dest}"));
            return Ok(());
        }
        Err("expected a u64 zero test".into())
    }

    pub(super) fn store(&mut self, e: &PureExpr, base: usize) -> Result<()> {
        let mut bank = self.bank;
        let src = self.operand(None, e, &mut bank)?;
        self.emit(format!("str {src}, [x{base}], #8"));
        Ok(())
    }
}

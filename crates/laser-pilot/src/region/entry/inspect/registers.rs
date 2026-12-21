//! @ref LLP 0049.017.014#register-returns — a private call
//! describes every physical input, including each view's length.
use super::Result;

#[derive(Clone, Copy, Debug)]
pub(super) struct Reg {
    pub n: usize,
    pub wide: bool,
}

pub(super) struct Convention<'a> {
    pub text: &'a str,
    pub inputs: Vec<Reg>,
    pub result: Reg,
}

impl Reg {
    fn parse(text: &str) -> Result<Self> {
        let text = text.trim();
        let invalid = || format!("expected a register w0..w17 or x0..x17, saw {text}");
        let (width, digits) = text.split_at_checked(1).ok_or_else(invalid)?;
        let wide = match width {
            "w" => false,
            "x" => true,
            _ => return Err(invalid()),
        };
        let n = digits
            .parse::<usize>()
            .ok()
            .filter(|n| *n < 18 && n.to_string() == digits)
            .ok_or_else(invalid)?;
        Ok(Self { n, wide })
    }
}

impl<'a> Convention<'a> {
    pub fn parse(text: &'a str) -> Result<Self> {
        let (args, result) = text
            .split_once("->")
            .ok_or("expected registers INPUTS -> RESULT")?;
        let mut inputs = Vec::new();
        let mut used = 0u32;
        if !args.trim().is_empty() {
            for arg in args.split(',') {
                let reg = Reg::parse(arg)?;
                if used & (1 << reg.n) != 0 {
                    return Err(format!("overlapping register inputs at x{}", reg.n));
                }
                used |= 1 << reg.n;
                inputs.push(reg);
            }
        }
        Ok(Self {
            text,
            inputs,
            result: Reg::parse(result)?,
        })
    }
}

pub(super) struct Slots<'a> {
    pub convention: Option<&'a Convention<'a>>,
    pub count: usize,
}

impl Slots<'_> {
    pub fn next(&mut self, wide: bool) -> Result<usize> {
        let i = self.count;
        self.count += 1;
        if let Some(c) = self.convention {
            let r = c.inputs.get(i).ok_or("missing input register")?;
            if r.wide != wide {
                return Err(format!("wrong width for input register {}", i + 1));
            }
            Ok(r.n)
        } else if i < 7 {
            Ok(i)
        } else {
            Err("result pointer must fit in x0..x7".into())
        }
    }

    pub fn output(self, wide: bool) -> Result<Option<usize>> {
        if let Some(c) = self.convention {
            if self.count != c.inputs.len() {
                return Err("extra input registers".into());
            }
            if c.result.wide != wide {
                return Err("wrong result register width".into());
            }
            Ok(None)
        } else {
            Ok(Some(self.count))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Plan;

    #[test]
    fn no_module_substitution_for_a_private_call() {
        let module = |mode: &str| {
            let src = format!(
                "@export_abi\npub fn f({mode}a:Slice[u32])->u32:\n\tfacets no_gc, fuel\n\tcertify no_alloc\n\treturn a.len\n"
            );
            let (k, _) = laser_syntax::compact::lower_selection(&src).unwrap();
            let m = laser_ir::elaborate_k("test", &k, &[], None).0;

            m
        };
        let input = module("");
        let edit = module("edit ");
        let error = module("bogus:Unknown,");
        assert!(error.has_errors() && !input.has_errors() && !edit.has_errors());
        let source = "machine arm64 f abi align 4:\n\tclobber x0\n\tregisters x3,w2 -> w0\n\tentry:\n\t\tstr w2,[x3]\n\t\tmov w0,w2\n\t\tret\n";
        let stage = std::path::Path::new(".");
        for (bound, supplied) in [(None, &input), (Some(&error), &error)] {
            let plan = Plan::parse_in(source, bound).unwrap();
            assert!(
                plan.obligations(supplied, stage, false)
                    .unwrap_err()
                    .contains("same checked")
            );
        }
        let plan = Plan::parse_in(source, Some(&input)).unwrap();
        assert!(
            plan.obligations(&edit, std::path::Path::new("."), false)
                .unwrap_err()
                .contains("same checked")
        );
    }
}

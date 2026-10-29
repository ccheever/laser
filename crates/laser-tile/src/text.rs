use crate::model::*;
use std::fmt::Write;

#[derive(Clone, Debug)]
struct Token {
    text: String,
    line: usize,
    column: usize,
}

fn lex(source: &str) -> Result<Vec<Token>> {
    let bytes = source.as_bytes();
    let (mut at, mut line, mut column) = (0, 1, 1);
    let mut tokens = Vec::new();
    while at < bytes.len() {
        let c = bytes[at];
        if c.is_ascii_whitespace() {
            if c == b'\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
            at += 1;
            continue;
        }
        if bytes[at..].starts_with(b"//") {
            while at < bytes.len() && bytes[at] != b'\n' {
                at += 1;
                column += 1;
            }
            continue;
        }
        let start = at;
        if c.is_ascii_alphabetic() || c == b'_' {
            at += 1;
            while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_') {
                at += 1;
            }
        } else if c.is_ascii_digit() {
            at += 1;
            while at < bytes.len() && bytes[at].is_ascii_digit() {
                at += 1;
            }
            if at + 1 < bytes.len() && bytes[at] == b'.' && bytes[at + 1].is_ascii_digit() {
                at += 1;
                while at < bytes.len() && bytes[at].is_ascii_digit() {
                    at += 1;
                }
            }
            if at < bytes.len() && (bytes[at] == b'e' || bytes[at] == b'E') {
                at += 1;
                if at < bytes.len() && matches!(bytes[at], b'+' | b'-') {
                    at += 1;
                }
                while at < bytes.len() && bytes[at].is_ascii_digit() {
                    at += 1;
                }
            }
        } else if bytes[at..].starts_with(b"..") || bytes[at..].starts_with(b"->") {
            at += 2;
        } else if b"{}[](),;:=+-*".contains(&c) {
            at += 1;
        } else {
            return Err(Diagnostic::new(
                "E_PARSE",
                format!("{line}:{column}: unexpected byte {c}"),
            ));
        }
        tokens.push(Token {
            text: source[start..at].into(),
            line,
            column,
        });
        column += at - start;
    }
    tokens.push(Token {
        text: "<eof>".into(),
        line,
        column,
    });
    Ok(tokens)
}

pub fn parse(source: &str) -> Result<Kernel> {
    Parser {
        tokens: lex(source)?,
        at: 0,
    }
    .kernel()
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> &str {
        &self.tokens[self.at].text
    }
    fn error(&self, message: impl AsRef<str>) -> Diagnostic {
        let t = &self.tokens[self.at];
        Diagnostic::new(
            "E_PARSE",
            format!(
                "{}:{}: {} (found '{}')",
                t.line,
                t.column,
                message.as_ref(),
                t.text
            ),
        )
    }
    fn eat(&mut self, text: &str) -> bool {
        if self.peek() == text {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, text: &str) -> Result<()> {
        if self.eat(text) {
            Ok(())
        } else {
            Err(self.error(format!("expected '{text}'")))
        }
    }
    fn name(&mut self) -> Result<String> {
        if !valid_name(self.peek()) {
            return Err(self.error("expected identifier"));
        }
        let name = self.peek().to_string();
        self.at += 1;
        Ok(name)
    }
    fn element(&mut self) -> Result<ElementType> {
        let element = match self.peek() {
            "f32" => ElementType::F32,
            "f16" => ElementType::F16,
            "bf16" => ElementType::BF16,
            "i32" => ElementType::I32,
            "u8" => ElementType::U8,
            "q4b32" => ElementType::Q4B32,
            _ => return Err(self.error("expected element type")),
        };
        self.at += 1;
        Ok(element)
    }
    fn expr(&mut self) -> Result<Expr> {
        let mut e = self.product()?;
        loop {
            if self.eat("+") {
                e = Expr::Add(Box::new(e), Box::new(self.product()?));
            } else if self.eat("-") {
                e = Expr::Sub(Box::new(e), Box::new(self.product()?));
            } else {
                return Ok(e);
            }
        }
    }
    fn product(&mut self) -> Result<Expr> {
        let mut e = self.atom()?;
        while self.eat("*") {
            e = Expr::Mul(Box::new(e), Box::new(self.atom()?));
        }
        Ok(e)
    }
    fn atom(&mut self) -> Result<Expr> {
        if self.eat("(") {
            let e = self.expr()?;
            self.expect(")")?;
            return Ok(e);
        }
        if self.eat("-") {
            if let Ok(n) = format!("-{}", self.peek()).parse::<i64>() {
                self.at += 1;
                return Ok(Expr::Int(n));
            }
            return Ok(Expr::Sub(Box::new(Expr::Int(0)), Box::new(self.atom()?)));
        }
        if self.eat("ceildiv") {
            self.expect("(")?;
            let a = self.expr()?;
            self.expect(",")?;
            let b = self.expr()?;
            self.expect(")")?;
            return Ok(Expr::CeilDiv(Box::new(a), Box::new(b)));
        }
        if let Ok(n) = self.peek().parse::<i64>() {
            self.at += 1;
            return Ok(Expr::Int(n));
        }
        Ok(Expr::Name(self.name()?))
    }
    fn shape(&mut self) -> Result<ShapeExpr> {
        self.expect("[")?;
        let a = self.expr()?;
        self.expect(",")?;
        let b = self.expr()?;
        self.expect("]")?;
        Ok([a, b])
    }
    fn mask(&mut self) -> Result<bool> {
        if self.eat("masked") {
            Ok(true)
        } else if self.eat("unmasked") {
            Ok(false)
        } else {
            Err(self.error("expected 'masked' or 'unmasked'"))
        }
    }
    fn literal(&mut self) -> Result<String> {
        let sign = if self.eat("-") { "-" } else { "" };
        if self.peek() == "<eof>" {
            return Err(self.error("expected literal"));
        }
        let literal = format!("{sign}{}", self.peek());
        self.at += 1;
        Ok(literal)
    }
    fn kernel(&mut self) -> Result<Kernel> {
        self.expect("kernel")?;
        let name = self.name()?;
        self.expect("{")?;
        self.expect("params")?;
        self.expect("[")?;
        let mut parameters = Vec::new();
        if !self.eat("]") {
            loop {
                parameters.push(self.name()?);
                if self.eat("]") {
                    break;
                }
                self.expect(",")?;
            }
        }
        self.expect(";")?;
        let mut buffers = Vec::new();
        while matches!(self.peek(), "read" | "write") {
            let access = if self.eat("read") {
                Access::Read
            } else {
                self.expect("write")?;
                Access::Write
            };
            let name = self.name()?;
            self.expect(":")?;
            let element = self.element()?;
            let shape = self.shape()?;
            let tile = if self.eat("tile") {
                Some(self.shape()?)
            } else {
                None
            };
            self.expect(";")?;
            buffers.push(BufferParam {
                name,
                element,
                shape,
                access,
                tile,
            });
        }
        self.expect("grid")?;
        let grid = self.shape()?;
        self.expect(";")?;
        let mut body = Vec::new();
        while self.peek() != "}" {
            body.push(self.statement()?);
        }
        self.expect("}")?;
        self.expect("<eof>")?;
        Ok(Kernel {
            name,
            parameters,
            buffers,
            grid,
            body,
        })
    }
    fn statement(&mut self) -> Result<Statement> {
        if self.eat("store") {
            let buffer = self.name()?;
            let origin = self.shape()?;
            self.expect("=")?;
            let value = self.name()?;
            let masked = self.mask()?;
            self.expect(";")?;
            return Ok(Statement::Store {
                buffer,
                origin,
                value,
                masked,
            });
        }
        if self.eat("for") {
            return self.for_loop();
        }
        let name = self.name()?;
        self.expect("=")?;
        let op = self.op()?;
        self.expect(";")?;
        Ok(Statement::Let { name, op })
    }
    fn for_loop(&mut self) -> Result<Statement> {
        let index = self.name()?;
        self.expect("in")?;
        let start = self.expr()?;
        self.expect("..")?;
        let end = self.expr()?;
        self.expect("carry")?;
        self.expect("(")?;
        let mut carries = Vec::new();
        if !self.eat(")") {
            loop {
                let argument = self.name()?;
                self.expect("=")?;
                let initial = self.name()?;
                self.expect("->")?;
                let result = self.name()?;
                carries.push(Carry {
                    argument,
                    initial,
                    result,
                });
                if self.eat(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        self.expect("{")?;
        let mut body = Vec::new();
        while self.peek() != "yield" {
            body.push(self.statement()?);
        }
        self.expect("yield")?;
        let mut yields = Vec::new();
        if !self.eat(";") {
            loop {
                yields.push(self.name()?);
                if self.eat(";") {
                    break;
                }
                self.expect(",")?;
            }
        }
        self.expect("}")?;
        Ok(Statement::For {
            index,
            start,
            end,
            carries,
            body,
            yields,
        })
    }
    fn op(&mut self) -> Result<Op> {
        if self.eat("attend_decode") {
            let query = self.name()?;
            self.expect(",")?;
            let kcache = self.name()?;
            self.expect(",")?;
            let vcache = self.name()?;
            self.expect(",")?;
            let len = self.expr()?;
            self.expect(",")?;
            let splits = self.expr()?;
            return Ok(Op::AttendDecode(DecodeAttention {
                query,
                kcache,
                vcache,
                len,
                splits,
            }));
        }
        if self.eat("load") {
            let buffer = self.name()?;
            let origin = self.shape()?;
            self.expect("tile")?;
            let shape = self.shape()?;
            let masked = self.mask()?;
            let padding = if self.eat("else") {
                Some(self.literal()?)
            } else {
                None
            };
            return Ok(Op::Load {
                buffer,
                origin,
                shape,
                masked,
                padding,
            });
        }
        if self.eat("splat") {
            let element = self.element()?;
            let shape = self.shape()?;
            let literal = self.literal()?;
            return Ok(Op::Splat {
                element,
                shape,
                literal,
            });
        }
        if self.eat("convert") {
            let value = self.name()?;
            self.expect("to")?;
            return Ok(Op::Convert {
                value,
                to: self.element()?,
            });
        }
        if self.eat("dequant_q4b32") {
            return Ok(Op::DequantQ4B32 {
                value: self.name()?,
            });
        }
        if self.eat("reduce") {
            let op = if self.eat("sum") {
                Reduction::Sum
            } else {
                self.expect("max")?;
                Reduction::Max
            };
            let value = self.name()?;
            self.expect("axis")?;
            let axis = self
                .peek()
                .parse()
                .map_err(|_| self.error("expected reduction axis 0 or 1"))?;
            self.at += 1;
            return Ok(Op::Reduce { op, value, axis });
        }
        if self.eat("matmul") {
            let lhs = self.name()?;
            self.expect(",")?;
            let rhs = self.name()?;
            self.expect(",")?;
            let init = self.name()?;
            self.expect("as")?;
            return Ok(Op::Matmul {
                lhs,
                rhs,
                init,
                accumulator: self.element()?,
            });
        }
        let op = match self.peek() {
            "add" => Binary::Add,
            "sub" => Binary::Sub,
            "mul" => Binary::Mul,
            "div" => Binary::Div,
            "max" => Binary::Max,
            _ => return Err(self.error("expected tile operation")),
        };
        self.at += 1;
        let lhs = self.name()?;
        self.expect(",")?;
        let rhs = self.name()?;
        Ok(Op::Binary { op, lhs, rhs })
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !matches!(
            name,
            "kernel"
                | "params"
                | "read"
                | "write"
                | "grid"
                | "store"
                | "for"
                | "in"
                | "carry"
                | "yield"
                | "tile"
                | "ceildiv"
        )
}

fn expr(e: &Expr) -> String {
    match e {
        Expr::Int(n) => n.to_string(),
        Expr::Name(n) => n.clone(),
        Expr::Add(a, b) => format!("({} + {})", expr(a), expr(b)),
        Expr::Sub(a, b) => format!("({} - {})", expr(a), expr(b)),
        Expr::Mul(a, b) => format!("({} * {})", expr(a), expr(b)),
        Expr::CeilDiv(a, b) => format!("ceildiv({}, {})", expr(a), expr(b)),
    }
}
fn shape(s: &ShapeExpr) -> String {
    format!("[{}, {}]", expr(&s[0]), expr(&s[1]))
}
fn mask(m: bool) -> &'static str {
    if m { "masked" } else { "unmasked" }
}

pub fn print(kernel: &Kernel) -> String {
    let mut out = format!(
        "kernel {} {{\n  params [{}];\n",
        kernel.name,
        kernel.parameters.join(", ")
    );
    for b in &kernel.buffers {
        let access = if b.access == Access::Read {
            "read"
        } else {
            "write"
        };
        writeln!(
            out,
            "  {access} {}: {}{}{};",
            b.name,
            b.element,
            shape(&b.shape),
            b.tile
                .as_ref()
                .map(|s| format!(" tile {}", shape(s)))
                .unwrap_or_default()
        )
        .unwrap();
    }
    writeln!(out, "  grid {};", shape(&kernel.grid)).unwrap();
    print_block(&kernel.body, 1, &mut out);
    out.push_str("}\n");
    out
}

fn print_block(body: &[Statement], indent: usize, out: &mut String) {
    let pad = "  ".repeat(indent);
    for statement in body {
        match statement {
            Statement::Let { name, op } => {
                let text = match op {
                    Op::AttendDecode(a) => format!(
                        "attend_decode {}, {}, {}, {}, {}",
                        a.query,
                        a.kcache,
                        a.vcache,
                        expr(&a.len),
                        expr(&a.splits)
                    ),
                    Op::Splat {
                        element,
                        shape: s,
                        literal,
                    } => format!("splat {element}{} {literal}", shape(s)),
                    Op::Load {
                        buffer,
                        origin,
                        shape: s,
                        masked,
                        padding,
                    } => format!(
                        "load {buffer} {} tile {} {}{}",
                        shape(origin),
                        shape(s),
                        mask(*masked),
                        padding
                            .as_ref()
                            .map(|n| format!(" else {n}"))
                            .unwrap_or_default()
                    ),
                    Op::Binary { op, lhs, rhs } => {
                        let op = match op {
                            Binary::Add => "add",
                            Binary::Sub => "sub",
                            Binary::Mul => "mul",
                            Binary::Div => "div",
                            Binary::Max => "max",
                        };
                        format!("{op} {lhs}, {rhs}")
                    }
                    Op::Convert { value, to } => format!("convert {value} to {to}"),
                    Op::Reduce { op, value, axis } => {
                        let op = if *op == Reduction::Sum { "sum" } else { "max" };
                        format!("reduce {op} {value} axis {axis}")
                    }
                    Op::Matmul {
                        lhs,
                        rhs,
                        init,
                        accumulator,
                    } => format!("matmul {lhs}, {rhs}, {init} as {accumulator}"),
                    Op::DequantQ4B32 { value } => format!("dequant_q4b32 {value}"),
                };
                writeln!(out, "{pad}{name} = {text};").unwrap();
            }
            Statement::Store {
                buffer,
                origin,
                value,
                masked,
            } => {
                writeln!(
                    out,
                    "{pad}store {buffer} {} = {value} {};",
                    shape(origin),
                    mask(*masked)
                )
                .unwrap();
            }
            Statement::For {
                index,
                start,
                end,
                carries,
                body,
                yields,
            } => {
                let carries = carries
                    .iter()
                    .map(|c| format!("{} = {} -> {}", c.argument, c.initial, c.result))
                    .collect::<Vec<_>>()
                    .join(", ");
                writeln!(
                    out,
                    "{pad}for {index} in {} .. {} carry ({carries}) {{",
                    expr(start),
                    expr(end)
                )
                .unwrap();
                print_block(body, indent + 1, out);
                writeln!(out, "{pad}  yield {};", yields.join(", ")).unwrap();
                writeln!(out, "{pad}}}").unwrap();
            }
        }
    }
}

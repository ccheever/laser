//! C library operations after argument modes and snapshot decisions.
use super::*;

impl Fx<'_> {
    pub(super) fn builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> Op {
        let plain = |code: String| Op { code, temp: false };
        match op {
            Builtin::BytesGet => {
                let bytes = self.expr(&args[0]).code;
                let index = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "if ({index} < ({bytes})->len) {{ {}.tag = 1; {}.u.v1.f0 = buf_data({bytes})[{index}]; }}",
                    r.code, r.code
                );
                r
            }
            Builtin::ListClear | Builtin::ListReverse => {
                let xs = self.expr(&args[0]).code;
                let Ty::List(elem) = &args[0].ty else {
                    unreachable!()
                };
                if op == Builtin::ListClear {
                    let drop = self.types.drop_of(elem, &format!("&({xs})->ptr[i]"));
                    let _ = writeln!(
                        self.out,
                        "for (uint64_t i = 0; i < ({xs})->len; i++) {{ {drop} }} ({xs})->len = 0;"
                    );
                } else {
                    let elem = self.types.name(elem);
                    let _ = writeln!(
                        self.out,
                        "for (uint64_t i = 0, n = ({xs})->len; i < n / 2; i++) {{ {elem} v = ({xs})->ptr[i]; ({xs})->ptr[i] = ({xs})->ptr[n - i - 1]; ({xs})->ptr[n - i - 1] = v; }}"
                    );
                }
                plain("0".into())
            }
            Builtin::StrAppendPlace => {
                let ExprKind::BorrowMut(place) = &args[0].kind else {
                    unreachable!()
                };
                // Assignment already checks the write. Taking is delayed until
                // all operands finish, so propagation cannot empty the source.
                let dst = self.borrow(place, Check::Read).code;
                let suffixes: Vec<_> = args[1..].iter().map(|a| self.expr(a).code).collect();
                let r = self.temp(result, &format!("*{dst}"));
                let _ = writeln!(self.out, "memset({dst}, 0, sizeof(*{dst}));");
                for suffix in suffixes {
                    let _ = writeln!(
                        self.out,
                        "append_buf(&{}, buf_data({suffix}), ({suffix})->len);",
                        r.code
                    );
                }
                r
            }
            Builtin::ListEmpty => self.temp(result, "{0}"),
            Builtin::ListLast | Builtin::ListPop => {
                // @ref LLP 0007#q2-lexer-native--2026-10-23 — last clones; pop transfers the payload
                let xs = self.expr(&args[0]).code;
                let Ty::Option(elem) = result else {
                    unreachable!()
                };
                let r = self.temp(result, "{0}");
                let ptr = format!("&({xs})->ptr[({xs})->len - 1]");
                let value = if op == Builtin::ListLast {
                    self.types.clone_of(elem, &ptr)
                } else {
                    format!("*({ptr})")
                };
                let _ = writeln!(
                    self.out,
                    "if (({xs})->len) {{ {r}.tag = 1; {r}.u.v1.f0 = {value};",
                    r = r.code
                );
                if op == Builtin::ListPop {
                    let _ = writeln!(
                        self.out,
                        "memset({ptr}, 0, sizeof(*({ptr}))); ({xs})->len--;"
                    );
                }
                self.out.push_str("}\n");
                r
            }
            Builtin::ListPush => {
                let list = self.expr(&args[0]).code;
                let item = self.expr(&args[1]);
                let item = self.consume(item);
                let f = self.types.fn_name(&args[0].ty);
                let _ = writeln!(self.out, "push_{f}({list}, {item});");
                plain("0".into())
            }
            Builtin::ByteExtend => {
                let xs = self.expr(&args[0]).code;
                let source = self.expr(&args[1]).code;
                let _ = writeln!(
                    self.out,
                    "append_buf({xs}, buf_data({source}), ({source})->len);"
                );
                plain("0".into())
            }
            Builtin::ListExtend => {
                let xs = self.expr(&args[0]).code;
                let other = format!("(&{})", self.expr(&args[1]).code);
                let Ty::List(elem) = &args[0].ty else {
                    unreachable!()
                };
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P52: extend consumes its source, including its elements
                let elem = self.types.name(elem);
                let _ = writeln!(
                    self.out,
                    "if (({other})->len > ({xs})->cap - ({xs})->len) ({xs})->ptr = lsr_grow(({xs})->ptr, &({xs})->cap, ({xs})->len + ({other})->len, sizeof({elem}));\nif (({other})->len) memcpy(({xs})->ptr + ({xs})->len, ({other})->ptr, ({other})->len * sizeof({elem}));\n({xs})->len += ({other})->len; ({other})->len = 0;"
                );
                plain("0".into())
            }
            Builtin::ListJoin => {
                let xs = self.expr(&args[0]).code;
                let sep = self.expr(&args[1]).code;
                self.temp(
                    result,
                    &format!("lsr_join(({xs})->ptr, ({xs})->len, {sep})"),
                )
            }
            Builtin::BytesSlice => {
                let xs = self.expr(&args[0]).code;
                let start = self.expr(&args[1]).code;
                let end = self.expr(&args[2]).code;
                self.temp(result, &format!("lsr_bytes_slice({xs}, {start}, {end})"))
            }
            Builtin::ListSlice => {
                let xs = self.expr(&args[0]).code;
                let start = self.expr(&args[1]).code;
                let end = self.expr(&args[2]).code;
                let _ = writeln!(self.out, "lsr_slice_bounds({start}, {end}, ({xs})->len);");
                let Ty::List(elem) = result else {
                    unreachable!()
                };
                let list = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                let i = self.fresh("i");
                let item = self.types.clone_of(elem, &format!("&({xs})->ptr[{i}]"));
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i} = {start}; {i} < {end}; {i}++) {push}(&{}, {item});",
                    list.code
                );
                list
            }
            Builtin::Len => {
                let x = self.expr(&args[0]).code;
                let len = if matches!(args[0].ty, Ty::View(_)) && !is_ref(&args[0]) {
                    format!("({x}).len")
                } else {
                    format!("({x})->len")
                };
                self.temp(result, &len)
            }
            Builtin::ViewToList => {
                let v = self.expr(&args[0]).code;
                if crate::c_types::is_buf(result) {
                    return self.temp(
                        result,
                        &format!("copy_buf(&(lsr_buf){{ .ptr = ({v}).ptr, .len = ({v}).len }})"),
                    );
                }
                let Ty::List(elem) = result else {
                    unreachable!("a list of {result:?}")
                };
                let list = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                let i = self.fresh("i");
                let item = self.types.clone_of(elem, &format!("&({v}).ptr[{i}]"));
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i} = 0; {i} < ({v}).len; {i}++) {push}(&{}, {item});",
                    list.code
                );
                list
            }
            Builtin::StrStripPrefix | Builtin::StrStripSuffix => {
                let text = self.expr(&args[0]).code;
                let pattern = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let suffix = op == Builtin::StrStripSuffix;
                let offset = if suffix {
                    format!("({text})->len - ({pattern})->len")
                } else {
                    "0".into()
                };
                let (start, end) = if suffix {
                    ("0".into(), offset.clone())
                } else {
                    (format!("({pattern})->len"), format!("({text})->len"))
                };
                let _ = writeln!(
                    self.out,
                    "if (({pattern})->len <= ({text})->len && (({pattern})->len == 0 || memcmp(buf_data({text}) + ({offset}), buf_data({pattern}), (size_t)({pattern})->len) == 0)) {{ {r}.tag = 1; {r}.u.v1.f0 = lsr_substring({text}, {start}, {end}); }}",
                    r = r.code
                );
                r
            }
            Builtin::StrSlice => {
                let text = self.expr(&args[0]).code;
                let start = self.expr(&args[1]).code;
                let end = self.expr(&args[2]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "if (!lsr_str_boundary({text}, {start}) || {start} > {end}) {{ {r}.tag = 1; {r}.u.v1.f0.offset = {start}; }} else if (!lsr_str_boundary({text}, {end})) {{ {r}.tag = 1; {r}.u.v1.f0.offset = {end}; }} else {{ {r}.u.v0.f0 = lsr_substring({text}, {start}, {end}); }}",
                    r = r.code
                );
                r
            }
            Builtin::StrBytes | Builtin::BytesToList => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("copy_buf({x})"))
            }
            Builtin::BytesFromList => {
                let x = self.expr(&args[0]);
                let x = self.consume(x);
                self.temp(result, &x)
            }
            Builtin::StrFromUtf8 => {
                let x = self.expr(&args[0]);
                let x = self.consume(x);
                let bytes = self.fresh("b");
                let bad = self.fresh("bad");
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{{ lsr_buf {bytes} = {x}; uint64_t {bad}; if (lsr_utf8(buf_data(&{bytes}), {bytes}.len, &{bad})) {{ lsr_compact_string(&{bytes}); {r}.tag = 0; {r}.u.v0.f0 = {bytes}; }} else {{ drop_buf(&{bytes}); {r}.tag = 1; {r}.u.v1.f0.offset = {bad}; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::IsNone | Builtin::IsSome => {
                let x = self.expr(&args[0]).code;
                let tag = if op == Builtin::IsNone { 0 } else { 1 };
                self.temp(&Ty::Bool, &format!("(({x})->tag == {tag})"))
            }
            Builtin::Clone => {
                let x = self.expr(&args[0]).code;
                let init = self.types.clone_of(result, &x);
                self.temp(result, &init)
            }
            Builtin::ArgsList => {
                let args = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                let i = self.fresh("arg");
                let _ = writeln!(
                    self.out,
                    "for (int {i} = 0; {i} < ({args}).count; {i}++) {{ char *s = ({args}).values[{i}]; uint64_t n = strlen(s), bad; if (!lsr_utf8((uint8_t*)s, n, &bad)) lsr_trap(\"E_CONVERSION_FAILED\", \"argument is not UTF-8\"); lsr_buf b = {{ .ptr = (uint8_t*)s, .len = n }}; {push}(&{}, copy_buf(&b)); }}",
                    r.code
                );
                r
            }
            Builtin::EnvGet => {
                self.expr(&args[0]);
                let key = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{r}.tag = lsr_env_get({key}, &{r}.u.v1.f0);",
                    r = r.code
                );
                r
            }
            Builtin::FsReadDir | Builtin::DirRead => {
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let call = if op == Builtin::FsReadDir {
                    format!("lsr_read_dir({})", a[1])
                } else {
                    format!("lsr_dir_read({}, {})", a[0], a[1])
                };
                let field = if op == Builtin::FsReadDir {
                    "dir"
                } else {
                    "value"
                };
                let h = self.fresh("host");
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{{ lsr_host_result {h} = {call}; if ({h}.error < 0) {r}.u.v0.f0 = {h}.{field}; else {{ {r}.tag = 1; {r}.u.v1.f0.tag = (uint32_t){h}.error; {r}.u.v1.f0.u.v5.f0 = {h}.message; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::DirOpenRead
            | Builtin::FileReadLine
            | Builtin::FileReadLineInto
            | Builtin::FileRead => {
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let call = match op {
                    Builtin::DirOpenRead => format!("lsr_file_open({}, {})", a[0], a[1]),
                    Builtin::FileReadLine => format!("lsr_file_line({})", a[0]),
                    Builtin::FileReadLineInto => format!("lsr_file_line_into({}, {})", a[0], a[1]),
                    _ => format!("lsr_file_read({}, {})", a[0], a[1]),
                };
                let h = self.fresh("file");
                let r = self.temp(result, "{0}");
                let value = match op {
                    Builtin::DirOpenRead => format!("{r}.u.v0.f0 = {h}.file;", r = r.code),
                    Builtin::FileReadLine => format!(
                        "{r}.u.v0.f0.tag = {h}.some; {r}.u.v0.f0.u.v1.f0 = {h}.host.value;",
                        r = r.code
                    ),
                    Builtin::FileReadLineInto => format!("{r}.u.v0.f0 = {h}.some;", r = r.code),
                    _ => format!("{r}.u.v0.f0 = {h}.host.value;", r = r.code),
                };
                let _ = writeln!(
                    self.out,
                    "{{ lsr_file_result {h} = {call}; if ({h}.host.error < 0) {{ {value} }} else {{ {r}.tag = 1; {r}.u.v1.f0.tag = (uint32_t){h}.host.error; {r}.u.v1.f0.u.v5.f0 = {h}.host.message; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::FileClose => {
                let file = self.expr(&args[0]).code;
                let _ = writeln!(
                    self.out,
                    "(void)lsr_file_live({file}); lsr_close_file({file});"
                );
                plain("0".into())
            }
            Builtin::Print => {
                self.expr(&args[0]);
                let text = self.expr(&args[1]).code;
                let _ = writeln!(
                    self.out,
                    "fwrite(buf_data({text}), 1, (size_t)({text})->len, stdout);"
                );
                plain("0".into())
            }
            Builtin::NumberFromInt => {
                let x = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(self.out, "{}.f0 = lsr_signed_text((long long){x});", r.code);
                r
            }
            Builtin::NumberToFloat => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("lsr_number_float(&({x})->f0)"))
            }
            Builtin::JsonPrint => {
                let value = self.expr(&args[0]).code;
                let out = self.expr(&args[1]).code;
                // Pilot constructs the text before extending the destination.
                let text = self.temp(&Ty::Bytes, "{0}");
                let _ = writeln!(
                    self.out,
                    "lsr_json_print({value}, &{text}); if (!({out})->len) {{ drop_buf({out}); *({out}) = {text}; memset(&{text}, 0, sizeof {text}); }} else append_buf({out}, {text}.ptr, {text}.len);",
                    text = text.code
                );
                plain("0".into())
            }
            Builtin::FloatIsNan => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("isnan({x})"))
            }
            Builtin::FloatToString => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("lsr_float_text({x})"))
            }
            Builtin::IntToString => {
                let x = self.expr(&args[0]).code;
                let signed = matches!(&args[0].ty, Ty::Int(k) if k.is_signed());
                let init = if signed {
                    format!("lsr_signed_text((long long)({x}))")
                } else {
                    format!("lsr_unsigned_text((unsigned long long)({x}))")
                };
                self.temp(result, &init)
            }
            Builtin::StrStartsWith | Builtin::StrEndsWith => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(
                    result,
                    &format!("lsr_str_affix({a}, {b}, {})", op == Builtin::StrEndsWith),
                )
            }
            Builtin::StrRepeat => {
                let (a, n) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(result, &format!("lsr_str_repeat({a}, {n})"))
            }
            Builtin::StrSplit => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                let list = self.temp(result, "{0}");
                let push = self.types.fn_name(result);
                let cursor = self.fresh("cursor");
                let piece = self.fresh("piece");
                let _ = writeln!(
                    self.out,
                    "{{ uint64_t {cursor} = 0; lsr_buf {piece}; while (lsr_split_next({a}, {b}, &{cursor}, &{piece})) push_{push}(&{}, {piece}); }}",
                    list.code
                );
                list
            }
            Builtin::StrConcat => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(result, &format!("lsr_concat({a}, {b})"))
            }
            Builtin::StrAppend => {
                let a = self.expr(&args[0]);
                let a = self.consume(a);
                let b = self.expr(&args[1]).code;
                self.temp(result, &format!("lsr_concat_owned({a}, {b})"))
            }
            Builtin::IntTryFrom(k) => {
                let x = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{r}.tag = k_{}_try_from{}({x}, &{r}.u.v1.f0);",
                    k.name(),
                    if args[0].ty == Ty::F64 { "_float" } else { "" },
                    r = r.code
                );
                r
            }
            Builtin::Int(op) => {
                let Ty::Int(k) = &args[0].ty else {
                    unreachable!("integer method on {:?}", args[0].ty)
                };
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let f = format!("k_{}_{}", k.name(), op.name());
                if op.checked() {
                    let r = self.temp(result, "{0}");
                    let _ = writeln!(
                        self.out,
                        "{r}.tag = {f}({}, &{r}.u.v1.f0);",
                        a.join(", "),
                        r = r.code
                    );
                    r
                } else {
                    self.temp(result, &format!("{f}({})", a.join(", ")))
                }
            }
        }
    }
}

//! C library operations after argument modes and snapshot decisions.
use super::*;

impl Fx<'_> {
    pub(super) fn builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> Op {
        let plain = |code: String| Op { code, temp: false };
        if let Some(value) = self.list_builtin(op, result, args) {
            return value;
        }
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
            Builtin::CapsFake => self.temp(result, "lsr_caps_new(false, 0, NULL)"),
            Builtin::ArgsSet => {
                let cap = self.expr(&args[0]).code;
                let xs = self.expr(&args[1]).code;
                let _ = writeln!(
                    self.out,
                    "lsr_require_fake({cap}); lsr_entries_drop(({cap})->args); ({cap})->args=NULL; {{ lsr_entry **tail=&({cap})->args; for (uint64_t i=0; i<({xs})->len; i++) {{ lsr_entry *e=lsr_alloc(sizeof(*e)); *e=(lsr_entry){{.value=copy_buf(&({xs})->ptr[i])}}; *tail=e; tail=&e->next; }} }}"
                );
                plain("0".into())
            }
            Builtin::ArgsList | Builtin::ConsoleOutput => {
                let cap = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                if op == Builtin::ConsoleOutput {
                    let _ = writeln!(
                        self.out,
                        "if (({cap})->host) lsr_trap(\"E_UNSUPPORTED\", \"console.output on host Console\");"
                    );
                }
                let field = if op == Builtin::ArgsList {
                    "args"
                } else {
                    "output"
                };
                let _ = writeln!(
                    self.out,
                    "for (lsr_entry *e=({cap})->{field}; e; e=e->next) {push}(&{}, copy_buf(&e->value));",
                    r.code
                );
                if op == Builtin::ArgsList {
                    let _ = writeln!(
                        self.out,
                        "if (({cap})->host) for (int i=0; i<({cap})->count; i++) {{ char *s=({cap})->values[i]; uint64_t n=strlen(s), bad; if (!lsr_utf8((uint8_t*)s,n,&bad)) lsr_trap(\"E_CONVERSION_FAILED\",\"argument is not UTF-8\"); lsr_buf b={{.ptr=(uint8_t*)s,.len=n}}; {push}(&{},copy_buf(&b)); }}",
                        r.code
                    );
                }
                r
            }
            Builtin::EnvSet | Builtin::FsSeed => {
                let cap = self.expr(&args[0]).code;
                let key = self.expr(&args[1]).code;
                let value = self.expr(&args[2]).code;
                let f = if op == Builtin::EnvSet {
                    "lsr_caps_env_set"
                } else {
                    "lsr_seed"
                };
                let _ = writeln!(self.out, "{f}({cap}, {key}, {value});");
                plain("0".into())
            }
            Builtin::DirList => {
                let dir = self.expr(&args[0]).code;
                let out = self.temp(result, "{0}");
                let push = self.types.fn_name(&Ty::List(Box::new(Ty::Str)));
                let _ = writeln!(
                    self.out,
                    "{{ lsr_host_result r = lsr_fake_list(*({dir})); if (r.error >= 0) {{ {out}.tag = 1; {out}.u.v1.f0.tag = (uint32_t)r.error; {out}.u.v1.f0.u.v5.f0 = r.message; }} else {{ for (lsr_entry *e=r.entries; e; e=e->next) push_{push}(&{out}.u.v0.f0, copy_buf(&e->value)); }} lsr_entries_drop(r.entries); }}",
                    out = out.code
                );
                out
            }
            Builtin::DirReadOnly => {
                let dir = self.expr(&args[0]).code;
                self.temp(result, &format!("lsr_read_only(*({dir}))"))
            }
            Builtin::EnvGet => {
                let cap = self.expr(&args[0]).code;
                let key = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{r}.tag = lsr_caps_env_get({cap}, {key}, &{r}.u.v1.f0);",
                    r = r.code
                );
                r
            }
            Builtin::FsReadDir
            | Builtin::FsWriteDir
            | Builtin::DirRead
            | Builtin::DirWrite
            | Builtin::DirCreate
            | Builtin::DirRemove
            | Builtin::DirSub => {
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let call = if matches!(op, Builtin::FsReadDir | Builtin::FsWriteDir) {
                    format!(
                        "lsr_caps_dir({}, {}, {})",
                        a[0],
                        a[1],
                        op == Builtin::FsWriteDir
                    )
                } else {
                    let n = match op {
                        Builtin::DirRead => 0,
                        Builtin::DirWrite => 1,
                        Builtin::DirCreate => 2,
                        Builtin::DirRemove => 3,
                        _ => 4,
                    };
                    format!(
                        "lsr_fake_op(*({}), {}, {}, {n})",
                        a[0],
                        a[1],
                        a.get(2).map(String::as_str).unwrap_or("NULL")
                    )
                };
                let field = if matches!(
                    op,
                    Builtin::FsReadDir | Builtin::FsWriteDir | Builtin::DirSub
                ) {
                    "dir"
                } else {
                    "value"
                };
                let h = self.fresh("host");
                let r = self.temp(result, "{0}");
                let success = if matches!(
                    op,
                    Builtin::DirWrite | Builtin::DirCreate | Builtin::DirRemove
                ) {
                    String::new()
                } else {
                    format!("{r}.u.v0.f0 = {h}.{field};", r = r.code)
                };
                let _ = writeln!(
                    self.out,
                    "{{ lsr_host_result {h} = {call}; if ({h}.error < 0) {{ {success} }} else {{ {r}.tag = 1; {r}.u.v1.f0.tag = (uint32_t){h}.error; {r}.u.v1.f0.u.v5.f0 = {h}.message; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::Print => {
                let cap = self.expr(&args[0]).code;
                let text = self.expr(&args[1]).code;
                let _ = writeln!(self.out, "lsr_caps_print({cap}, {text});");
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
            Builtin::IntParse(k) => {
                let text = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let (lo, hi) = k.range();
                let lo = if lo < 0 {
                    format!("-(__int128){}ULL", -lo)
                } else {
                    "0".into()
                };
                let n = self.fresh("parsed");
                let cty = self.types.name(&Ty::Int(k));
                let _ = writeln!(
                    self.out,
                    "{{ __int128 {n}; {r}.tag = lsr_parse_int({text}, {lo}, (__int128){hi}ULL, &{n}); if ({r}.tag) {r}.u.v1.f0 = ({cty}){n}; }}",
                    r = r.code
                );
                r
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
            Builtin::ListCallback(..) => unreachable!(),
            Builtin::ListInsert
            | Builtin::ListRemove
            | Builtin::ListGet
            | Builtin::ListFirst
            | Builtin::ListContains
            | Builtin::ListIndexOf
            | Builtin::ListSort
            | Builtin::ListTake
            | Builtin::ListSkip
            | Builtin::ListZip
            | Builtin::ListEnumerate => unreachable!(),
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

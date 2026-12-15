"""Replace only the supported cursor operations in the scratch crate."""
import os
from pathlib import Path
import shutil

here = Path.cwd()
assert here.is_relative_to(Path(os.environ["TMPDIR"]).resolve())
src = here / "work/contract/syntax/src"
adapter = Path(__file__).parent
shutil.copyfile(adapter / "cst_build.rs", src / "cst_build.rs")

def replace(path, start, stop, replacement):
    file = src / path
    text = file.read_text()
    assert text.count(start) == 1 and text.count(stop) == 1
    a = text.index(start)
    b = text.index(stop, a)
    file.write_text(text[:a] + replacement + text[b:])

replace("parser.rs", "                    errors.sort_by_key(", "                    let kept =",
        "                    let errors = ordered_errors(None, errors);\n")
with (src / "parser.rs").open("a") as file:
    file.write((adapter / "file.rs").read_text())
replace("parser/migration.rs", "    let bad: Vec<u32>", "    let partial = Partial {", """    let n = lexed.len();
    let mut rows: Vec<_> = lexed.into_iter().map(SyntaxError::from).collect();
    let hidden = match parsed {
        Ok(_) => Vec::new(),
        Err(partial) => {
            rows.extend(partial.errors);
            partial.hidden
        }
    };
    let all = ordered_errors(Some(n), rows);
""")
replace("parser.rs", "                    if !file.components.is_empty() {\n                        errors.extend(file.properties", "                    file.deferred = deferred;", """                    let mut message = [0; 80];
                    let property = syntax_ffi::cs_p_property_errors(
                        file.components.len().try_into().unwrap(),
                        file.properties.len().try_into().unwrap(),
                        &mut message,
                    ).unwrap();
                    assert_eq!(property.status, 0);
                    if property.value != 0 {
                        let text = std::str::from_utf8(&message[..property.value as usize]).unwrap();
                        errors.extend(file.properties.iter().map(|p| SyntaxError {
                            id: "syntax-property-component",
                            message: text.into(),
                            span: p.span,
                        }));
                    }
""")
replace("cst.rs", "pub fn lex_cst(src:", "/// Physical units admitted", """pub fn lex_cst(src: &str) -> Vec<CstToken> {
    let mut leaves = vec![0; src.len() * 5];
    let mut stack = vec![0; src.len() + 1];
    let r = syntax_ffi::cs_lex_cst(src.as_bytes(), &mut leaves, &mut stack).unwrap();
    assert_eq!(r.status, 0);
    leaves[..r.count as usize * 5]
        .chunks_exact(5)
        .map(|row| CstToken {
            kind: crate::cst_build::kind(row[0]),
            text: src[row[1] as usize..row[2] as usize].to_string(),
            start: row[1] as usize,
            end: row[2] as usize,
            line: row[3],
            col: row[4],
        })
        .collect()
}

""")
file = src / "cst.rs"
code = file.read_text()
start = code.index("    let before: Vec<&str> = src.lines()")
assert code[start:].count("pub fn") == 0
file.write_text(code[:start] + """    let (raw, events) = crate::parser::parse_cst_events(src);
    let (leaves, rows) = crate::cst_build::build_rows(src, &raw, events);
    let report = syntax_ffi::cs_measure_edit_geometry(
        src.as_bytes(), wrapped.as_bytes(), &leaves, &rows, crate::parse(slipped).is_ok(),
    ).unwrap();
    EditGeometryReport {
        wrap_diff_lines: report.wrap_diff_lines as usize,
        silent_reparent_on_slip: report.silent_reparent_on_slip,
        cst_roundtrip_exact: report.cst_roundtrip_exact,
    }
}
""")

replace("parser.rs", "    fn node(&mut self, out: &mut Vec<Node>)",
        "    /// Whether the line begins", (adapter / "nodes.rs").read_text())
replace("parser.rs", "    pub(super) fn stmt(&mut self, action: Span)",
        "    // ---- view ", (adapter / "statements.rs").read_text() + "\n")
replace("parser/blocks.rs", "pub(crate) struct CstSink {",
        "    /// Deterministic sequential binder", (adapter / "intervals.rs").read_text() + "\n")
replace("parser.rs", "    p.cst = Some(blocks::CstSink::default());",
        "    let _ = p.file_all();", "    p.cst = Some(blocks::CstSink::with_tokens(&p.tokens));\n")

replace("parser/blocks.rs", "    /// Deterministic sequential binder", "    /// Execute ",
        (adapter / "lines.rs").read_text() + "\n")
replace("parser/blocks.rs", "    /// Consume an optional line terminator:", "    /// Parse action `if`", "")
replace("parser.rs", "    fn newline(&mut self)", "    /// Consume `Indent`",
        "    fn newline(&mut self) -> R<()> { self.consume_line(2).map(|_| ()) }\n\n")
replace("parser.rs", "    fn block_more(&mut self)", "    fn required_block<T>",
        "    fn block_more(&mut self) -> bool { self.consume_line(1).unwrap() }\n\n")
replace("parser/blocks.rs", "    /// Parse action `if`",
        "    /// Parse action `match`", (adapter / "branches.rs").read_text() + "\n")
replace("parser.rs", "    opt_seq: u32,", "    /// Optional parser-driven lossless",
        "    opt_seq: u32,\n    loan: std::cell::OnceCell<(Vec<u32>, Vec<u8>)>,\n")
replace("parser/migration.rs", "            opt_seq: 0,", "            cst: None,",
        "            opt_seq: 0,\n            loan: Default::default(),\n")

replace("parser.rs", "    fn expect_punct(&mut self,", "    fn newline(&mut self)",
        (adapter / "consume.rs").read_text() + "\n")
shutil.copyfile(adapter / "names.rs", src / "parser/names.rs")
replace("parser.rs", "    lines: Vec<&'src str>,", "    #[cfg(test)]\n    spelling_work:",
        "    lines: Vec<u32>,\n    line_count: u32,\n")
replace("parser/migration.rs", "            lines: Vec::new(),", "            #[cfg(test)]\n            spelling_work:",
        "            lines: Vec::new(),\n            line_count: 0,\n")
replace("parser/migration.rs", "    /// Read the original digits", "pub(crate) fn parsed_with_edits(",
        (adapter / "repair_adapter.rs").read_text() + "\n")
replace("parser/migration.rs", "        let lines: Vec<_> = src.lines().collect();", "    if lexed.is_empty()",
        (adapter / "margins.rs").read_text())
replace("cst.rs", "impl CstNode {", "/// Tokenize `src` into a byte-exact stream",
        (adapter / "public_tree.rs").read_text() + "\n")
replace("parser/blocks.rs", "    /// Parse an indented Slate block", "    // Keep an immutable row loan per parser",
        (adapter / "body.rs").read_text() + "\n")

file = src / "parser/blocks.rs"
code = file.read_text()
a = code.index("    /// Parse action `match`")
assert code[a:].count("fn ") == 1
file.write_text(code[:a] + (adapter / "matches.rs").read_text())
replace("parser/blocks.rs", "    /// Execute ", "    pub(super) fn block_or_brace<T>(",
        (adapter / "discard.rs").read_text() + "\n")
replace("parser.rs", "    fn peek(&self) -> &Token", "    fn err<T>(",
        (adapter / "position.rs").read_text() + "\n")
replace("parser/migration.rs", '    if !src.contains("option")', "        return src;",
        "    if !syntax_ffi::cs_p_optional_pass(src.as_bytes()).unwrap() {\n")
replace("parser/migration.rs", "    if let Some(file) = file.filter(", "        let mut state = [p.line_count", """    let result = syntax_ffi::cs_p_recovery_result(
        lexed.len().try_into().unwrap(), file.as_ref().map_or(u32::MAX, |_| 0),
        p.margin_ranges.len().try_into().unwrap(),
    ).unwrap();
    if result.value != 0 {
        let file = file.unwrap();
""")
replace("parser/migration.rs", "    if lexed.is_empty()", "        return (parsed, p.edits);",
        "    if result.status == 0 {\n")
replace("parser/migration.rs", "    p.pos = start + 2;", "#[cfg(test)]\n#[derive(Clone, Copy, Debug, Default", """    let head = start.try_into().unwrap();
    let count = tokens.len().try_into().unwrap();
    let boundary = |at| syntax_ffi::cs_p_attribute_boundary(head, count, at).unwrap() as usize;
    p.pos = boundary(u32::MAX);
    p.attr_value()?;
    Ok(p.tokens[boundary(p.pos.try_into().unwrap())].span)
}

""")
replace("parser.rs", "    fn use_decl(", "    /// `fn name(param:", (adapter / "imports.rs").read_text() + "\n\n")
replace("parser.rs", "    /// Whether the line begins", "    /// An attribute\x27s value.", (adapter / "elements.rs").read_text() + "\n")
replace("parser.rs", "    fn literal_line(", "    fn action(", (adapter / "literals.rs").read_text() + "\n")
replace("parser.rs", "    fn attr_value(&mut self)", "    fn call_args(&mut self)", (adapter / "attributes.rs").read_text())
replace("parser.rs", "    fn call_args(&mut self)", "}\n\nfn describe(",
        (adapter / "calls.rs").read_text())

replace("parser.rs", "            errors.append(&mut self.recovered);",
        "                    let declared = |name:", """            let result = self.declaration_result(
                start, declared.is_err(), errors.len(), file.components.is_empty(),
            );
            errors.append(&mut self.recovered);
            if let Err(error) = declared { errors.push(error); }
            assert_eq!(result.value as usize, errors.len());
            match result.status {
                0 => continue,
                23 => return Err(self.partial(None, errors)),
                24 => {
""")
replace("parser.rs", "                Err(e) => {\n                    errors.push(e);",
        "    fn partial(&mut self,", """                _ => panic!("unexpected declaration result"),
            }
        }
    }

""")
replace("parser.rs", "    /// What the declaration refused", "    /// One top-level declaration",
        (adapter / "recover.rs").read_text() + "\n" + (adapter / "resolve.rs").read_text() + "\n")
replace("parser.rs", "                    let declared = |name:", "                    let mut message = [0; 80];",
        "                    let deferred = self.resolve_calls(&file, &mut errors);\n")

# Retain the typed output actions of each declaration child. Dispatch,
# header diagnostics and timeline rows come from the K parser.
file = src / "parser.rs"
code = file.read_text()
a = code.index("    /// One top-level declaration")
b = code.index("    /// " + chr(96) + "use A, B as C", a)
dispatch = code[a:b]
def arm(word):
    return '                TokenKind::Ident(w) if w == "' + word + '" => '
def replace_arms(begin, end, value):
    global dispatch
    pos = dispatch.index(begin)
    dispatch = dispatch[:pos] + value + dispatch[dispatch.index(end, pos):]
replace_arms(arm("routes"), arm("type"), "                2 => file.routes = Some(self.routes_decl()?),\n")
replace_arms(arm("enum"), arm("style"), """                5 => {
                    if self.is_slate_enum_eq_ahead() {
                        file.enums.push(self.slate_enum_eq_decl()?);
                    } else {
                        let span = self.expect_word("enum")?;
                        let name = self.named_ident(span)?;
                        self.parse_enum_vocab(name, span)?;
                    }
                }
""")
replace_arms(arm("timeline"), arm("color-profile"), "                15 => self.timeline_row(file)?,\n")
replace_arms("                other => {", "\n            }\n        }\n        Ok(true)",
             '                _ => panic!("unknown declaration"),')
words = "font sound routes type collection enum style api assert preview app data decoration atom keyframes timeline color-profile theme fn source test component members use".split()
for idx, word in enumerate(words):
    if idx not in (2, 5, 15):
        assert dispatch.count(arm(word)) == 1
        dispatch = dispatch.replace(arm(word), f"                {idx} => ")
dispatch = dispatch.replace("match self.peek_kind()", "match self.declaration_head(file.routes.is_some())?")
dispatch = dispatch.replace('TokenKind::Ident(w) if matches!(w.as_str(), "always" | "after" | "never")', "24")
dispatch = dispatch.replace('TokenKind::Ident(w) if LAUNCH.contains(&w.as_str())', "25")
dispatch = dispatch.replace('TokenKind::Newline | TokenKind::Punct(";")', "26")
dispatch = dispatch.replace("TokenKind::Eof", "27").replace('TokenKind::Punct("/-")', "28")
assert "TokenKind::" not in dispatch
file.write_text(code[:a] + (adapter / "heads.rs").read_text() + "\n" + dispatch + code[b:])
replace("parser.rs", "    fn action(&mut self, comp_name:",
        "    // K commits the cursor and child depth", "")
replace("parser.rs", "    /// " + chr(96) + "fn name(param:",
        "    /// One line of " + chr(96) + "attr=literal",
        (adapter / "signatures.rs").read_text() + "\n")
replace("parser.rs", "fn duplicate<T>(", "impl Parser<'_> {", "")
replace("parser.rs", "fn describe(k: &TokenKind)", "// Thin projections in the integration copy.",
        (adapter / "printed.rs").read_text() + "\n")
replace("parser.rs", "        if !matches!(self.peek_kind(), TokenKind::Indent) {",
        "        self.block_rest(item)", """        let (tokens, _) = self.loan.get_or_init(|| self.token_window(0, self.tokens.len()));
        let r = syntax_ffi::cs_p_indent(self.pos.try_into().unwrap(), tokens).unwrap();
        assert!(r.status <= 1);
        self.pos = r.value as usize;
        if r.status == 0 { return Ok(Vec::new()); }
""")
replace("parser.rs", "        let body = self.block(item)?;", "    // ---- declarations", """        let body = self.block(item)?;
        let mut dst = vec![0; construct.len() + 64];
        let n = syntax_ffi::cs_p_required(
            body.len().try_into().unwrap(), construct.as_bytes(), &mut dst,
        ).unwrap();
        assert_ne!(n, u32::MAX);
        if n == 0 { return Ok(body); }
        dst.truncate(n as usize);
        Err(SyntaxError {
            id: "syntax-empty-block",
            message: String::from_utf8(dst).unwrap(),
            span,
        })
    }

""")
replace("parser.rs", "                    file.names = std::mem::take(&mut self.names);",
        '                _ => panic!("unexpected declaration result"),',
        """                    file.names = std::mem::take(&mut self.names);
                    return self.publish_file(file, errors, normalize);
                }
""")
for kind, label, var, child, field, end in (
    (14, "keyframes", "decl", "keyframes_decl", "keyframes", "file.keyframes.push(decl);"),
    (19, "source", "decl", "source_decl", "sources", "file.sources.push(decl);"),
    (21, "component", "component", "component", "components", "file.components.push(component);"),
    (22, "members block", "block", "members_block", "members", "file.members = Some(block);"),
):
    begin = f"                    let {var} = self.{child}()?;"
    replace("parser.rs", begin, "                    " + end, begin + f"""
                    Self::admit_named(
                        {kind}, "{label}", &{var}.name, {var}.span,
                        file.{field}.iter().map(|prior| (prior.name.as_str(), prior.span)),
                    )?;
""")
replace("parser.rs", "    /// One top-level declaration", "    fn declaration(&mut self,",
        (adapter / "publication.rs").read_text() + "\n")

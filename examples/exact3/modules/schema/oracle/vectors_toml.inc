// The TOML vectors of vectors.rs, kept apart for the 1,500-line cap.
fn toml_cases() {
    fn check(raw:&str) {
        let schema=ModuleSchema::from_toml(raw);
        let protocol=ProtocolSchema::from_toml(raw);
        vector("module_schema_from_toml",raw,schema.map(|v|serde_json::to_string(&v).unwrap()));
        vector("protocol_schema_from_toml",raw,protocol.map(|v|serde_json::to_string(&v).unwrap()));
    }
    // Audit F6. A TOML string passed to a non-string visitor is printed
    // with Rust Debug escaping, including in flattened protocol fields.
    for value in [r"\u0000",r"\e",r"gh\t\\\uE6F0",r"a\uFEFFb",r"a\u001fb",r"\u0008",r"\u000c",r"\u007f",r"\u0301",r#"\'"#,r#"a\"b"#] {
        let header="package_id = 'local/demo'\nkind = 'app-local'\n";
        check(&format!("{header}[[shapes]]\nname = 'S'\nfields = [{{ name = 'f', type = {{ kind = 'int', min = \"{value}\" }} }}]\n"));
        check(&format!("{header}slices = \"{value}\"\nproviders = []\n"));
        check(&format!("{header}slices = []\nproviders = [\"{value}\"]\n"));
        check(&format!("{header}slices = []\nproviders = []\nresponse_predicates = \"{value}\"\n"));
    }
    // Reconstruct the reported 50-line F7 conflict. The original file
    // wasn't distributed with the report. Keep the offending token at 41:7.
    let base="package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    let root="[[activation_roots]]\nid='root'\nslice='main'\nkind='a'\n";
    let predicate="[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n";
    for wide in ["-4123358719813231449998813623460944","18446744073709551616","340282366920938463463374607431768211455","340282366920938463463374607431768211456","1e400","1"] {
        let input=format!("{base}{root}{predicate}{}\"k\" = {wide}\n{}","# pad\n".repeat(26),"# end\n".repeat(9));
        assert_eq!(input.lines().count(),50);
        assert!(input.lines().nth(40).unwrap().starts_with("\"k\" = "));
        check(&input);
        check(&format!("{base}{predicate}k = {wide}\n"));
        check(&format!("{base}{root}{}",predicate.replace("name='p'",&format!("name={wide}"))));
        check(&format!("{base}{root}{}",predicate.replace("op='eq'",&format!("op={wide}"))));
        check(&format!("{base}{root}{predicate}admission={wide}\n"));
        check(&format!("{base}{root}{predicate}k={wide}\n[[response_predicates]]\nname=1\n"));
        check(&format!("{base}{root}{predicate}k={wide}\n[zzz]\nvalue=18446744073709551616\n"));
        check(&format!("{base}extra = {wide}\n{root}{predicate}"));
        check(&format!("{base}{root}[[response_predicates]]\nk = {wide}\n"));
        check(&format!("{base}{root}{predicate}nested = {{ k = {wide} }}\n"));
        check(&format!("{base}{root}{}",predicate.replace("value=1",&format!("value=1, k={wide}"))));
    }
    for text in [
        "[[coordinators]\"]",
        "x-y = \"\\u",
        "link_unit = 07:32:000",
        "package_id='a/b'\nkind='app-local'\nslices=[{name='s', grants=[{kind='path-prefix',capability='x'}]}]\nproviders=[]",
        "package_id='a/b'\nkind='app-local'\nslices=[]\nproviders=[{name='x',targets=[[]]}]",
        "package_id='a/b'\nkind=1979-05-27\nslices=[]\nproviders=[]",
        "package_id='a/b'\nkind='app-local'\nslices=[]\nproviders=[]\npublished_values=[{name='x',slice='s',type={kind=9223372036854775808}}]",
        "kind='bogus'\nz=1e400",
        "x=1e400\nkind='app-local'\npackage_id='local/app'\nproviders=[]\nslices=[]",
        "slices=[{name='s',contributions=[{kind='adapter-sources',target={kind='list'},paths=[]}]}]",
        "package_id='a/b'\nkind='app-local'\nslices=[]\nproviders=[]\nstreams=[{name='s',slice='s',item={kind='bool'},contract={kind='lossless',capacity=-1,unused=1e400}}]",
        "package_id='a/b'\nkind='app-local'\nslices=[]\nproviders=[]\npublished_values=[{name='x',slice='s',type={kind='string',type=-92233720368547758080}}]",
        "x = { args =( [ }",
        "targets = [{ target = \"ios\", supported = true, min_ s = '1' }]",
        "x=[{a=1",
        "x=[{a=1 b=2}]",
        "x=[{a=1, b=}]\n",
        "package_id = 'local/demo'\nkind = 'app-local'\nslices = []\nproviders = []\n[[published_values]]\nname = 'v'\nslice = 's'\ntype = {kind='float',min=1e400,max=-1e400}\n",
        "package_id = 'local/demo'\nkind = 'app-local'\nslices = []\nproviders = []\n[[published_values]]\nname = 'v'\nslice = 's'\ntype = {kind='option',inner='attended'}\n",
        "package_id = 'local/demo'\nkind = 'app-local'\nslices = []\nproviders = []\n[[published_values]]\nname = 'v'\nslice = 's'\ntype = 4294967296\n",
        "package_id = 'local/demo'\nkind = 'app-local'\nslices = []\nproviders = []\n[[published_values]]\nname = 'v'\nslice = 's'\ntype = {kind='list',item=1}\n",
    ] {check(text);}
    for text in ["[a]\nx = 1\nx.y = 2\n", "package_id = \"\"\"\nhello\n", "package_id = \"\0\"\n", "item = { kind = \"list\"\n"] {check(text);}
    for raw in ["a50ed4f18adccc6c7=\t\"a\\nb\rend\"\n\n","a=\"b\r\nc\"","x='b\rc'"] {check(raw);}
    for raw in ["x=[1, # test\n 2","x=[[1,2], # test\n [1,2]","x=[{a=1}, # test\n {a=1}","[abc\r\nx=1","[abc\nx=1", "x=[1, 2]"] {check(raw);}
    let header="package_id='acme/demo'\nkind='first-party'\nslices=[]\nproviders=[]\n";
    for tail in ["# a\x7fb\n","# a\0b\n","# a\tb\n","# ab\n","x=1 # a\x7fb\n","x='# a\x7fb'\n",
                 "x = 1\r","x = 1\r\n","x = 1\ry=2\n","# ok\r","x = 1\n"] {
        check(&format!("{header}{tail}"));
    }
    for n in [78,79,80,81,82,120] {
        check(&format!("extra = {}1{}\n","[".repeat(n),"]".repeat(n)));
        check(&format!("x={}1{}\n","{a=".repeat(n),"}".repeat(n)));
    }
    for raw in ["item = { kind = \"list\"\n max_len=7 }", "item={a=1 b=2}", "item = { kind = \"list\"\nitem={kind='int'} }",
                "item=[1\n 2]", "x='a\0b'", "x=\"a\u{7f}b\"", "x=\"\"\"\nline\n", "[a.b]\nx=false\nx.y=2",
                "[[a]]\nx=[]\nx.y=3", "doc=\"\"\"\nhello\n\"\"\"\n", "doc=\x27\x27\x27\nhello\n"] {check(raw);}
    // U+0100 ends in 0x80, U+013F in 0xBF. Carets count bytes.
    for bad in ["A","Ā","Ŀ","က","😀","AĀĿ😀"] {
        check(&format!("slices='{bad}'\n"));
        check(&format!("response_predicates='{bad}'\n"));
    }
    for bad in ["kind='bad'\npackage_id=1", "package_id=1\nkind='bad'", "slices=1\nproviders=false", "providers=false\nslices=1",
                "slices=1\r\n", "slices=1\npackage_id=2", "package_id=2\nslices=1",
                "slices=1\nkind='bad'", "kind='bad'\nslices=1", "slices=[]\nproviders=[{targets=7}]",
                "slices=[{operations=5}]", "slices=[{name='Ā',operations=5}]", "slices=[{name='Ā',operations=5}]\r\n"] {
        check(bad);
    }
    for n in ["0","1","4294967294","4294967295","4294967296","-1","9223372036854775807",
              "9223372036854775808","18446744073709551615","18446744073709551616"] {
        for (kind,field) in [("string","max_bytes"),("list","item={kind='int'},max_len"),
                             ("int","min"),("float","max")] {
            check(&format!("package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n\
                [[shapes]]\nname='Choice'\nfields=[{{name='amount',type={{kind='{kind}',{field}={n}}}}}]\n"));
        }
    }
    // Exercise ModuleSchema directly, including serde error spans.
    let module_case=|raw:&str| vector("module_schema_from_toml",raw,
        ModuleSchema::from_toml(raw).map(|v|serde_json::to_string(&v).unwrap()));
    let prefix="package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for field in ["doc", "version", "operations", "streams", "allowed_profiles", "shapes", "enums", "activation_roots", "published_values", "views", "coordinators", "response_predicates"] {
        for value in ["1", "false", "\"a\"", "[]", "{}", "[{}]", "[1]", "[true]", "[\"q\"]", "1.0"] {
            module_case(&format!("{prefix}{field}={value}\n"));
        }
    }
    for raw in [
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname=1\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation=true\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='other'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=42\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='bad'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='request-field'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=false}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=true\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=1\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=[]\n",
        "x=[1,2,]",
        "x=1 2",
        "x=+_1",
        "x=.",
        "[a.b]\n[a]\n",
        "x = \"abc\n",
        "x = [\n1\n2]",
        "x = [true false]",
        "a=1\na.b=2",
        "key = @a",
        "x = [ { a = 1, a = 2 } ]",
        "a.b = 1\na.b = 2",
        "x = { a = b }",
        "x = { \"unterminated }",
        "x = { a = }",
        "x = [1, x]",
        "x = [\n   @\n]",
        "[[foo]]\na = 1\n[foo]",
        "a.b=1\n[a.b]",
        "x=2024-02-30",
        "x=\"a\"y",
        "x=9_223_372_036_854_775_808\ny=-9223372036854775809",
        "x=18446744073709551615\ndoc=18446744073709551616",
        "a=true\na.b=2",
        "a=\"a\"\na.b=2",
        "a=[]\na.b=2",
        "a=1.0\na.b=2",
        "a={a=2}\na.b=2",
        "a=1979-05-27\na.b=2",
        "x=9223372036854775808\n",
        "x=18446744073709551617\n",
        "x=1e8888\n",
        "x=\"a\\xGG\"\n",
        "x=\"a\\u0\"\n",
        "x=\"a\\u{00e9}\"\n",
        "x=1.2.3\n",
        "x=tru\n",
        "x=fals\n",
        "x=t\n",
        "x=abc def\n",
        "x=[[\n",
        "foo=\"a\"\nfoo=\"b\"\n",
        "x = { a = 1, a = 2 }\n",
        "x=[1\n",
        "x=0x\n",
        "x=0o\n",
        "x=0xfG\n",
        "x=0b10q\n",
        "x=0z1\n",
        "[@foo]\n",
        "[[a]\n\n",
        "x=\"\\q\"\n",
        "x=\"a\\\n",
        "x=1 # comment\n",
        "x=1.0e+\n",
        "x=NaN\n",
        "x=1 2\n",
        "x=0b_101\n",
        "x=0o9\n",
        "x=0xG\n",
        "x=0_x1\n",
        "x=2024-02-30\n",
        "x=2024-13-01\n",
        "x=25:00:00\n",
        "x=12:12:66\n",
        "x=\n",
        "x=\"#\n",
        "x=true\nx=false\n",
        "a.b=1\na.b=2\n",
        "x={foo=false}\n[x]\n",
        "x=1\ny=2\nx=3\n",
        "[a]\nb=1\n[a]\nc=2\n",
        "version=9223372036854775808\n",
        "doc=9223372036854775809\n",
        "doc=12:44:23\n",
        "kind=42\n",
        "allowed_profiles=[{direct={}}]\n",
        "allowed_profiles=[{x=1,y=2}]\n",
        "allowed_profiles=[{x=1}]\n",
        "allowed_profiles=[{direct=1}]\n",
        "operations=[{name=\"run\",\"slice\"=\"main\",affinity=\"background\"}]\n",
        "version=18446744073709551616",
        "version=-9223372036854775809",
        "version=-170141183460469231731687303715884105729",
        "version=+9_223_372_036_854_775_808",
        "version=0xFFFFFFFFFFFFFFFF",
        "version=999999999999999999999999999999999999999999999999",
        "x=999999999999999999999999999999999999999999",
        "x=340282366920938463463374607431768211455",
        "doc=340282366920938463463374607431768211455",
        "allowed_profiles=[{direct=[1]}]",
        "allowed_profiles=[{direct={}}]",
        "allowed_profiles=[{direct=1979-05-27}]",
        "allowed_profiles=[{direct=true}]",
        "allowed_profiles=[{direct=\"a\"}]",
        "allowed_profiles=[{direct=[]}]",
        "allowed_profiles=[{direct=1.0}]",
        "allowed_profiles=[{direct={a=2}}]",
    ] { module_case(&format!("{prefix}{raw}")); }
    for raw in [
        "key",
        "a = ",
        "@x = 1",
        "x == true",
        "x=+",
        "x=.1",
        "x=01",
        "x=1.",
        "x=1e",
        "x=0xGG",
        "x=0o9",
        "x=true false",
        "x=\"x\" abc",
        "x=\"abc",
        "x=\"\\q\"",
        "x='a",
        "x=[1,2",
        "x=[1 2]",
        "x={a=1",
        "x={a=1 b=2}",
        "[section",
        "[[section]",
        "[x]\n[x]\n",
        "x=1\nx=2\n",
        "x=1\n[x]\n",
        "x=9223372036854775808",
        "x=falsee",
        "x = # blah",
        "x =\n",
        "x=\"\\uD800\"",
        "x=0b2",
        "x=0b",
        "x=00.5",
        "x=03:88:01",
        "x=\"\"\"a",
        "[ ]",
        "[[ ]]",
        "x=]",
        "x=,",
        "x=[,]",
        "x={=1}",
        "x=[1,,]",
        "x=0x10__20",
    ] { module_case(raw); }
    // Exercise ProtocolSchema directly, including serde error spans.
    let protocol_case=|raw:&str| vector("protocol_schema_from_toml",raw,
        ProtocolSchema::from_toml(raw).map(|v|serde_json::to_string(&v).unwrap()));
    let prefix="package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for field in ["doc", "version", "operations", "streams", "allowed_profiles", "shapes", "enums", "activation_roots", "published_values", "views", "coordinators", "response_predicates"] {
        for value in ["1", "false", "\"a\"", "[]", "{}", "[{}]", "[1]", "[true]", "[\"q\"]", "1.0"] {
            protocol_case(&format!("{prefix}{field}={value}\n"));
        }
    }
    for raw in [
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname=1\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation=true\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='other'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=42\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='bad'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='request-field'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=false}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=true\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=1\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=[]\n",
        "x=9223372036854775808\n",
        "version=9223372036854775808\n",
        "doc=9223372036854775809\n",
        "doc=12:44:23\n",
        "x=1e8888\n",
        "kind=42\n",
        "allowed_profiles=[{direct={}}]\n",
        "allowed_profiles=[{x=1,y=2}]\n",
        "allowed_profiles=[{x=1}]\n",
        "allowed_profiles=[{direct=1}]\n",
        "operations=[{name=\"run\",\"slice\"=\"main\",affinity=\"background\"}]\n",
        "version=18446744073709551616",
        "version=-9223372036854775809",
        "version=-170141183460469231731687303715884105729",
        "version=+9_223_372_036_854_775_808",
        "version=0xFFFFFFFFFFFFFFFF",
        "version=999999999999999999999999999999999999999999999999",
        "x=999999999999999999999999999999999999999999",
        "x=340282366920938463463374607431768211455",
        "doc=340282366920938463463374607431768211455",
        "allowed_profiles=[{direct=[1]}]",
        "allowed_profiles=[{direct={}}]",
        "allowed_profiles=[{direct=1979-05-27}]",
        "allowed_profiles=[{direct=true}]",
        "allowed_profiles=[{direct=\"a\"}]",
        "allowed_profiles=[{direct=[]}]",
        "allowed_profiles=[{direct=1.0}]",
        "allowed_profiles=[{direct={a=2}}]",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=true}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=[]}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=\"x\"}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=9223372036854775808}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"str-lit\",value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=18446744073709551616}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=[1]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={eq={}}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={eq=2}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=[]\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',1]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit']\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['bad']\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',1,2]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',false]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
    ] { protocol_case(&format!("{prefix}{raw}")); }
    for raw in [
        "response_predicates=1\n",
        "package_id=1\nresponse_predicates=1\n",
    ] { protocol_case(raw); }
    for raw in ["", "kind='app-local'\n","package_id='local/scan'\n", "package_id='x'\nkind='bad'",
        "package_id='x'\nkind='app-local'\nslices=[]\nproviders=[]\n",
        "package_id='x'\nkind='app-local'\nslices=[]\nproviders=[]\n[[operations]]\nname='go'\n",
        "junk","x = ","[[bad","package_id='x'\npackage_id='y'\n","package_id=2\n","#hello\n"] {check(raw);}
    check(r#"package_id="local/foo"
kind="app-local"
providers=[]
slices=[]
doc="""camera \
    preview"""
"#);
    check(r#"# local module with nested rows
package_id = "local/\u0073canner"
kind = 'app-local'
doc = """A multi-line
document"""
version="1.0"
allowed_profiles = [ 'direct', # comment
  "app-drop", ]
[[shapes]]
name = "Result"
fields = [{name="value", type={kind="list",item={kind="named",name="Code"}}}]
[[slices]]
name = "core"
grants = [{kind="capability",name="media.camera"}]
[[providers]]
name = "default"
default_for_targets = ['ios']
[[providers.targets]]
target = 'ios'
supported = true
binding = "path.swift"
[[operations]]
name="scan"
slice="core"
affinity="main"
result={kind="unit"}
[[streams]]
name="scans"
slice="core"
item.kind="string"
contract.kind="latest-value"
[[response_predicates]]
name="ok"
operation="scan"
lhs={kind="request-field",field="count"}
rhs={kind="int-lit",value=1_024}
op="le"
"#);
    for text in ["package_id='local/foo'\nkind='app-local'\nslices=[]\nproviders=[]\n", "package_id='x'\nkind='app-local'\nproviders=[]\nslices=[{name='core'}]\n[[streams]]\nname='go'\nslice='core'\nitem={kind='bytes'}\ncontract={kind='lossless',capacity=0xff}\n","foo = true\n","package_id='x'\nkind=\"invalid\"\nslices=[]\nproviders=[]\n", "package_id='x'\nkind='app-local'\nslices=[1]\nproviders=[]\n"]{check(text);}
    for field in [
        "when=2024-02-29 12:30:45Z","limits=[0o123,0b100,0xff]","x=1__2",
        "x=0x_2","x=0b102","x=1_","x=01","x=+_2","x=bogus","x='abc","x=1,","x='abc' z=3",
        "doc=false","version=5.2","operations='x'","operations=false",
        "operations=[true]","operations=[{}]","allowed_profiles=['other']",
        "shapes=1","enums={}",
    ] {
        check(&format!("package_id='local/foo'\nkind='app-local'\nslices=[]\n{field}\nproviders=[]\n"));
    }
    for schema in [sample_media_schema(),sample_maps_schema(),two_slice_schema(),sample_schema()] {
        let text=toml::to_string(&schema).unwrap();
        assert_eq!(schema,ModuleSchema::from_toml(&text).unwrap());
        check(&text);
    }
}

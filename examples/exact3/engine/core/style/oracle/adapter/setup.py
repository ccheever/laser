from pathlib import Path
import shutil
here = Path(__file__).parent
folder = Path("workspace/engine/core/src/style_ir")
shutil.copyfile(here.parent/"values.rs", folder/"k_values.rs")
wire = folder/"wire.rs"
s = wire.read_text()
wire.write_text((here/"wire.rs").read_text()+"\n"+s[s.index("#[test]"):])

def body(text, signature, code):
    assert text.count(signature)==1,signature
    a = text.index("{",text.index(signature))
    b = text.index("\n    }",a)
    return text[:a+1]+"\n"+code+text[b:]

p = folder.with_suffix(".rs")
s = p.read_text()+"\nmod k_values;\n"
s = body(s,"fn accepts(self, v:",'''        let [tag,a,b,c] = k_values::words(v);
        core_k::core_style_validate_operand(self.0.into(),0,0,tag,a,b,c).unwrap()''')
s = body(s,"fn validate_operand(",'''        let [form,token,tag,a,b,c] = wire::operand_words(operand);
        core_k::core_style_validate_operand(self.0.into(),form,token,tag,a,b,c)
            .unwrap().then_some(()).ok_or(MalformedStyle)''')
s = body(s,"pub fn length(self, basis:",'''        let [tag,a,b,_] = k_values::words(self);
        let x=core_k::core_style_length(tag,a,b,basis).unwrap();
        if x==1<<63 { return Ok(None); }
        wire::result(x).map(|v|Some(v as i32))''')
s = body(s,"pub fn evaluate(self, basis:",'''        StyleValue::Calc(self).length(basis)?.ok_or(MalformedStyle)''')
s = body(s,"pub fn compile(rules:",'''        let src=wire::words(rules)?;
        wire::translate(true, &src, &[], rules.len(),0,0)''')
p.write_text(s)
shutil.copyfile(here/"tokens.rs", folder/"tokens.rs")

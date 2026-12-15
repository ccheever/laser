pub(crate) struct View<'a>(pub(crate) &'a [u8]);
impl<'a> View<'a>{
    pub(crate) fn word(&mut self)->u32{
        let (a,b)=self.0.split_at(4);self.0=b;u32::from_le_bytes(a.try_into().unwrap())
    }
    pub(crate) fn borrow(&mut self)->&'a str{
        let n=self.word() as usize;
        let (a,b)=self.0.split_at(n);self.0=b;std::str::from_utf8(a).unwrap()
    }
    pub(crate) fn text(&mut self)->String{self.borrow().to_owned()}
    pub(crate) fn id(&mut self)->&'static str{
        const IDS:&[&str]=&["", "forma-axes", "forma-axis-host", "forma-base-expression", "forma-cycle", "forma-dial", "forma-dial-inert", "forma-dial-range", "forma-duplicate", "forma-export", "forma-icon-axis", "forma-icon-name", "forma-indent", "forma-kind", "forma-length-size", "forma-motion-axis", "forma-motion-name", "forma-name-reserved", "forma-pair", "forma-reference-depth", "forma-residual", "forma-scheme-fixed", "forma-syntax", "forma-tuples", "forma-under-kind", "forma-under-light", "forma-under-role", "forma-unknown-axis", "forma-unknown-role", "forma-unknown-token", "forma-value-depth", "forma-value-size", "forma-var", "forma-when-ambiguous", "forma-whens", "forma.inherit-computed"];
        let want=self.borrow();IDS.iter().copied().find(|v|*v==want).unwrap_or_else(||panic!("unknown diagnostic {want}"))
    }
    pub(crate) fn diagnostic(&mut self)->crate::Diagnostic{
        let line=self.word();let col=self.word();let id=self.id();
        crate::Diagnostic::new(id,self.text(),line,col)
    }
}

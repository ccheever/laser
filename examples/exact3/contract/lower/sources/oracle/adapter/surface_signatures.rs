use crate::{LowerError,Lowerer};
use contract_syntax::{Expr,IdCarrier,Span};
use contract_types::{Scope,Shapes,Ty};
use exact_plan::SurfacesId;

impl SurfaceType {
    fn checked(t:&Ty,shapes:&Shapes,position:u32)->Self {
        let carrier=matches!(t,Ty::Id(_,IdCarrier::Number)) as u32;
        match cl_ffi::cl_sources_checked(crate::pack::ty(t),carrier,position).unwrap() {
            0=>Self::Number,
            1=>Self::String,
            2=>{let Ty::Enum(w)=t else{unreachable!()};Self::Enum(w.clone())}
            3=>Self::Bool,4=>Self::Unit,5=>Self::Option,
            6=>{let (Ty::List(item)|Ty::BoundedList(item,_))=t else{unreachable!()};Self::List(Box::new(Self::checked(item,shapes,1)))}
            7=>{
                let fields=match t{
                    Ty::TaggedEnum(n)=>shapes.enum_record_fields(n).unwrap_or_default(),
                    Ty::Record(n)=>shapes.map[n].clone(),
                    _=>unreachable!(),
                };
                Self::Record(fields.into_iter().map(|(name,ty)|(name,Self::checked(&ty,shapes,2))).collect())
            }
            8=>Self::NestedRecord,9=>Self::NestedList,10=>Self::Action,11=>Self::Unknown,
            _=>unreachable!()
        }
    }
}
impl Lowerer<'_>{
    pub(crate) fn surface(&mut self,value:&Expr,scope:&Scope,locals:u16,span:Span,instance:Option<u32>)->Result<SurfacesId,LowerError>{
        let (form,name,args):(u32,&str,&[Expr])=match value{
            Expr::Ident(n,_)=>(0,n,&[]),Expr::Call(n,a,_)=>(1,n,a),_=>(2,"",&[])
        };
        let capture=self.sites.as_ref().is_some_and(|s|s.surface_signatures.is_some());
        let checked=instance.and_then(|i|self.types.components[0].surface_arguments(i,span));
        match cl_ffi::cl_surface(form,args.len() as u32,capture,instance.is_some(),checked.map_or(u32::MAX,|c|c.len() as u32)).unwrap(){
            1=>return crate::err("lower-surface","a surface is a name or `name(args)`",span),
            2=>return crate::err("lower-surface-signature",format!("Drawer {name}: place the call on a canvas with a checked argument signature"),span),
            0=>(),_=>unreachable!()
        }
        crate::pack::reached("surface_signatures");
        let signature=capture.then(||checked.unwrap().iter().map(|t|SurfaceType::checked(t,&self.types.shapes,0)).collect());
        let mut codes=Vec::new();
        for arg in args {
            let (n,v)=match arg{Expr::NamedArg(n,v,_)=>(n.as_str(),v.as_ref()),_=>("",arg)};
            codes.push((n,self.expr_code(v,scope,locals)?));
        }
        let id=self.b.surface(name,&codes);
        if let Some(sig)=signature {self.sites.as_mut().unwrap().surface_signatures.as_mut().unwrap().insert(id.0,sig);}
        Ok(id)
    }
}

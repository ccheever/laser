use super::{bridge,schema};
pub(super) fn emit(schema:&exact_module_schema::ModuleSchema,module:&str,stem:&str,out:&mut String){
    let s=schema::schema_bytes(schema,module,stem);
    out.push_str(&bridge::text(|dst| bridge::ffi::at_packages_views(0,&s,dst)));
}

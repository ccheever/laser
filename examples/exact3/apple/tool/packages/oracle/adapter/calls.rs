pub(super) fn adapter(schema:&exact_module_schema::ModuleSchema,module:&str,stem:&str,out:&mut String){
    use super::{bridge,schema};
    let s=schema::schema_bytes(schema,module,stem);
    out.push_str(&bridge::text(|dst| bridge::ffi::at_packages_adapter(0,&s,dst)));
}

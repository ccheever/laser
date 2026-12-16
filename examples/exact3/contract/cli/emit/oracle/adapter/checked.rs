// Raw contract_types::Ty tags. The owner supplies both names and
// original field keys, including the flattened tagged-enum keys.
impl Table for Checked<'_> {
    type Id = Ty;
    fn lend(&self, ty: &Ty, out: &mut crate::typescript::Loan<Ty>) {
        match ty {
            Ty::Number => out.atom(0),
            Ty::Bool => out.atom(1),
            Ty::String => out.atom(2),
            Ty::Unit => out.atom(3),
            Ty::Option(t) => {
                out.atom(4);
                out.child((**t).clone());
            }
            Ty::List(t) => {
                out.atom(5);
                out.child((**t).clone());
            }
            Ty::Record(name) => {
                let Some((original, fields)) = self.shapes.map.get_key_value(name) else {
                    return out.atom(6);
                };
                out.row(
                    6,
                    Some(original),
                    self.aliases.get(original).map(String::as_str),
                    fields.len(),
                );
                for (key, child) in fields {
                    out.label(key);
                    out.child(child.clone());
                }
            }
            Ty::Id(_, contract_syntax::IdCarrier::Number) => out.atom(7),
            Ty::Id(_, contract_syntax::IdCarrier::String) => out.atom(8),
            Ty::Enum(values) => {
                out.row(9, None, None, values.len());
                for value in values {
                    out.label(value);
                }
            }
            Ty::TaggedEnum(name) => {
                let Some(fields) = self.shapes.enum_record_fields(name) else {
                    return out.atom(10);
                };
                out.row(
                    10,
                    Some(name),
                    self.aliases.get(name).map(String::as_str),
                    fields.len(),
                );
                for (key, child) in fields {
                    out.label(&key);
                    out.child(child);
                }
            }
            Ty::BoundedList(..) => out.atom(11),
            Ty::Action(_) => out.atom(12),
            Ty::Unknown => out.atom(13),
        }
    }
}

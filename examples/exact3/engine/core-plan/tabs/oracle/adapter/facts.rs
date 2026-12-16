use super::*;

// Loan the values and node keys. K returns indices into these loans.
pub(super) struct Input<'a> {
    pub keys: Vec<&'a str>,
    pub entries: Vec<Entry>,
    pub nodes: Vec<u32>,
    pub spans: Vec<u32>,
    pub text: Vec<u8>,
}

pub(super) fn input<'a>(nodes: &'a [Node<Value>], holes: &[String]) -> Input<'a> {
    let mut data=Input {keys:vec![],entries:vec![],nodes:vec![],spans:vec![],text:vec![]};
    for hole in holes {
        data.spans.extend([data.text.len() as u32,hole.len() as u32]);
        data.text.extend_from_slice(hole.as_bytes());
    }
    let mut stack:Vec<_>=nodes.iter().rev().map(|n|(n,0)).collect();
    while let Some((n,parent))=stack.pop() {
        let mut entry=Entry::default();
        for (field,value) in &n.fields {
            let index=match field {
                Field::Role=>Some(ROLE),
                Field::String(StringProperty::Id)=>Some(ID),
                Field::String(StringProperty::NavigationKey)=>Some(KEY),
                Field::String(StringProperty::NavigationBack)=>Some(BACK),
                Field::Column(prop,_)=>READ.iter().position(|r|*r as u16==*prop),
                _=>None,
            };
            if let Some(i)=index {entry.read(i,value.as_ref());}
        }
        let mask=entry.strings.iter().enumerate().fold(0,|bits,(i,s)|bits | ((s.is_some() as u32)<<i));
        data.nodes.extend([parent,n.declaration,data.text.len() as u32,n.row.key.len() as u32,
            mask,entry.selected as u32]);
        data.text.extend_from_slice(n.row.key.as_bytes());
        data.keys.push(&n.row.key);
        data.entries.push(entry);
        let id=data.entries.len() as u32;
        stack.extend(n.children.iter().rev().map(|c|(c,id)));
    }
    data
}

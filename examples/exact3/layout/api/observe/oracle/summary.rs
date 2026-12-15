let equal=(||{ BODY })();
let mut v=super::obs_wire::summary_style(style).to_vec();
let left=super::obs_wire::summary(a);
let right=super::obs_wire::summary(b);
assert!(left.len()+right.len()<=247);
{
    v.extend([equal as u64,left.len() as u64,right.len() as u64]);
    v.extend(left);
    v.extend(right);
    super::obs_wire::trace(2,&v);
}
equal

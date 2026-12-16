pub(super) fn harvest_hunks(rows: &mut Vec<serde_json::Value>){
    for diff in ["","+++ b/x\n@@ -2 +5,1 @@\n+abc\n", "+++ b/a\t\n@@ -1,3 +10,2 @@\r\n++\r\n+++ \n+++ b/a\n",
        "+++ /dev/null\n+zero\n", "+++ \"a\"\n", "+++ x", "+++ b/x\n@@ -2 +oops @@",
        "+++ b/a\n@@ - +18446744073709551616 @@\n", "+++ b/x\n@@ -2 +++7 @@\n+ABC\n+\n",
        "+++ b/leaf/new.md\n@@ -0,0 +1,6 @@\n+title\n+<<<<<<< current\n+left\n+=======\n+right\n+>>>>>>> incoming\n",
        "+++ b/a\n+one\ndiff --git x\n+skip\n+++ b/b\n+two\n"] {
        let span=|s:&str| ((s.as_ptr() as usize-diff.as_ptr() as usize) as u64)<<32|s.len() as u64;
        let mut result=vec![];
        let n=match additions(diff) {
            Ok(map)=>{
                for (file,lines) in map {
                    for (at,line) in lines {
                        result.extend([span(file),at as u64,span(line)]);
                    }
                }
                (result.len()/3) as i64
            }
            Err(e) if e.ends_with("use a plain path")=>-2,
            Err(_)=>-1,
        };
        rows.push(serde_json::json!(["diff",diff,n,result]));
    }
    for diff in ["", "@@ -1 +1 @@","@@ -1,0 +1,3 @@","@@ -2,3 +2,0 @@","@@ -0,0 +3 @@","@@ -bad,x +0 @@","@@ -1,2 +0\n@@ -5,0 +0","@@ -3,1 +3 @@\n@@ -4,2 +3 @@"] {
        let changed=unified_old_lines(diff);
        let hits:Vec<_>=(1..=8).map(|v|u32::from(changed.contains(&v)&&(v==1||!changed.contains(&(v-1))))).collect();
        rows.push(serde_json::json!(["changes",true,diff,hits]));
    }
    for text in ["","Diff in <stdin>:1:\n-x\n+y\n","Diff in <stdin>:4:\n+x\n+y","Diff in <stdin>:1::\n x\n-y\n-z\n+added\n ctx\n+later","Diff in <stdin>:x:\n+abc\n c\n-d\n"] {
        // RUSTFMT_HUNKS
        let hits:Vec<_>=(1..=8).map(|v|u32::from(changed.contains(&v)&&(v==1||!changed.contains(&(v-1))))).collect();
        rows.push(serde_json::json!(["changes",false,text,hits]));
    }
}

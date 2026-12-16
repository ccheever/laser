fn count() -> u64 {
    std::env::var("AH_COUNT").unwrap().parse().unwrap()
}
fn mix(i: u64) -> u64 {
    let mut x = i.wrapping_add(0x4013e6c77);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn xml_case(i: u64, x: u64, pkg: &str) -> String {
    let prefix = [
        "",
        "<hierarchy>",
        "</node><node package=\"foreign\">",
        "<node >",
        "<node package=\"",
        "<node class=\"parent\" package=\"P\" resource-id=\"P:id/x\" content-desc=\"&gt;\">",
    ][(x % 6) as usize]
        .replace("\"P", &format!("\"{pkg}"));
    let end = ["/>", ">", "", "></node>", ">\"", "/><node />"][(x / 6 % 6) as usize];
    let rect = [
        "[0,0][1,1]",
        "[-2147483648,+2][2147483647,00]",
        "[1,2][3,4]x",
        "[+0,][3,4]",
        "[2147483648,0][1,2]",
        "[0,0][-2147483649,0]",
        "[,]",
        "",
    ][(x / 36 % 8) as usize];
    let desc = [
        "&lt;&gt;&quot;&amp;&apos;",
        "&amp;lt;>",
        "😃\n",
        "\"><",
        "x\" text=\"y",
        "",
    ][(x / 288 % 6) as usize];
    let p = if x % 17 == 0 { "other" } else { pkg };
    let raw = String::from_utf8_lossy(&[i as u8]).into_owned();
    format!("{prefix}<node package=\"{p}\" bounds=\"{rect}\" checked=\"{}\" text=\"{i}{raw}{desc}\"{end}",x%2==0)
}
fn read_tree(xml: &str, stage: u32, n: usize) -> (Vec<u32>, Vec<u8>, bool) {
    let mut rows = vec![0; 14 * (n + 1)];
    let mut bytes = vec![0; xml.len()];
    let mut stack = vec![0; xml.len() / 7];
    let rc = k::ah_flight_tree(
        xml.as_bytes(),
        stage,
        &mut bytes,
        &mut rows[14..],
        &mut stack,
    )
    .unwrap_or_else(|e| panic!("{xml:?} {e:?}"));
    assert_eq!(rc >> 1, n as u32, "{xml:?}");
    (rows, bytes, rc & 1 != 0)
}
fn field<'a>(d: &'a [u8], r: &[u32], k: usize) -> &'a [u8] {
    &d[r[k] as usize..][..r[k + 1] as usize]
}
fn bounds(r: &[u32]) -> Option<(i32, i32, i32, i32)> {
    (r[8] & 8 != 0).then_some((r[9] as i32, r[10] as i32, r[11] as i32, r[12] as i32))
}

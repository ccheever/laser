fn hex(s:&str)->String {
    s.bytes().map(|b|format!("{b:02x}")).collect()
}
fn case(id:&str, html:&str) {
    let (code, text)=match emit_deferred_slot_template(id,html) {
        Ok(s)=>(s.len() as i64,s),
        Err(e)=>(match e {
            "invalid slot_id"=>-6,
            "deferred template must never contain inline <script>"=>-7,
            "deferred template must never contain closing </template>"=>-8,
            _=>panic!("{e}")
        },e.to_string())
    };
    println!("{}\t{}\t{}\t{}",hex(id),hex(html),code,hex(&text));
}
fn main(){
    fixtures();
    for i in 0..128u8 {
        case(&(i as char).to_string(), "");
    }
    case("", "<script");
    case("A-z_09","<Scrip");
    case("€","€");
    case("feed","</template<script");
    case("feed","</template");
    case("feed","<SCRIPT");
    case("feed","<scripture");
    case("feed","</TEMPLAT");
    case("feed","</templAte!");
    let mut seed=1184u32;
    for _ in 0..32 {
        let mut body=String::new();
        for _ in 0..6 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            body.push_str(["<","/TEMPLATE","script","€","a","<div>","\0","é"][(seed>>29) as usize]);
        }
        case("a_b",&body);
    }
}

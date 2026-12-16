use contract::edits::span_byte_range;
use contract_syntax::Span;
use std::{hint::black_box,time::Instant};
#[path="abi/span.rs"]
mod k;
fn main() {
    let rows:Vec<_>=include_str!("span.tsv").lines().map(|line|{
        let mut fields=line.split('\t');
        let bytes=fields.next().unwrap();
        let src=String::from_utf8((0..bytes.len()).step_by(2)
            .map(|i|u8::from_str_radix(&bytes[i..i+2],16).unwrap()).collect()).unwrap();
        let mut word=||fields.next().unwrap().parse::<u32>().unwrap();
        (src,Span::at(word(),word(),word(),0))
    }).collect();
    for pair in 0..8 {
        let mut samples = [(0,0);2];
        for turn in 0..2 {
            let arm=(turn+pair)%2;
            let now=Instant::now();
            let mut checksum=0u64;
            for _ in 0..500 {
                for (src,span) in black_box(&rows) {
                    let result=if arm==0 {
                        span_byte_range(src,*span)
                    } else {
                        let mut dst=[0;2];
                        let status=k::cli_span_byte_range(src.as_bytes(),span.line,span.col,span.end_col,&mut dst).unwrap();
                        assert!(status==0||status==1);
                        (status==1).then_some((dst[0] as usize,dst[1] as usize))
                    };
                    checksum=checksum.wrapping_mul(31).wrapping_add(result.map_or(0,|(a,b)|1+(a as u64)*257+b as u64));
                }
            }
            samples[arm]=(now.elapsed().as_nanos(),black_box(checksum));
        }
        assert_eq!(samples[0].1,samples[1].1);
        println!("{pair},{},{},{}",samples[0].0,samples[1].0,samples[0].1);
    }
}

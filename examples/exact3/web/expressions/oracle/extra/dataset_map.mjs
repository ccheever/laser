export function check({k,call}){
    if(!k.laser_web_dataset_constant)return
    function checkMap(src,want,cap=128,native=1) {
        const raw=Buffer.from(src)
        call("dataset_constant",[native,0,raw,Buffer.alloc(raw.length),Buffer.alloc(8)],
            cap,typeof want==="string"?Buffer.from(want):want)
    }
    // A shorter key precedes its extension even if its value starts with
    // a byte greater than the next byte of the longer key.
    checkMap('{"az":"b","a":"~"}','({"a":"~","az":"b"})')
    checkMap('{"a":"~","az":"b"}','({"a":"~","az":"b"})')
    for(const src of ['{bad:"b"}','{"\\uD800":"value"}','{"bad\\x":"b"}','{"a"',
        '{"a"="b"}','{"a":"b",','{"a":"b", ','{"a":"b",}']) checkMap(src,-9)
    checkMap('{"a":"b","c":"d"}','({"a":"b","c":"d"})')
    // Capacity failure on the first ordinary field precedes any later
    // invalid key. A retry with enough space must expose that key.
    checkMap('{"a":"1","zZ":"2"}',-1,2,0)
    checkMap('{"a":"1","zZ":"2"}',-7,128,0)
}

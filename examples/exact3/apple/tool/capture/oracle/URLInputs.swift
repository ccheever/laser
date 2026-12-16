
// A separate executable links both versions to the harness observer.
@MainActor func compare(_ count:Int) {
  func verify(_ condition: Bool, _ detail: @autoclosure ()->String) {
    if !condition {
      FileHandle.standardError.write(Data((detail()+"\n").utf8))
      exit(1)
    }
  }
  var seed:UInt64=0x7c9142c42dea55af
  func next()->Int {
    seed ^= seed << 13
    seed ^= seed >> 7
    seed ^= seed << 17
    return Int(seed & 0x7fffffff)
  }
  let schemes=["http","HTTPs","mailto","tel","file","filesystem","javascript","vbscript",
    "data","blob","about","view-source","jar","intent","content","app-settings","",
    "sms","exact3","com.Example.Notes","a+1","httpx","https.","aboutx","/relative"]
  let parts=["","///notes","a","?a=b","\u{00}","\r\n","🍂","%2f",":","/root","//example.com"," \t"]
  let boundary:[UInt32]=[0,1,0xd7ff,0xd800,0xdfff,0xe000,0x10ffff,0x110000,0xffffffff]
  let stock=Stock()
  let port=SessionView()
  let app=UIApplication.shared
  let prefix:[(UInt32,UInt32)]=[(57,0)]+"https://example.org/".unicodeScalars.map { (58,$0.value) }
  var opens=0
  var checked=0
  for i in 0..<count {
    let name=schemes[next()%schemes.count]
    let text=name+":"+parts[next()%parts.count]+parts[next()%parts.count]
    let info:[String:Any]=["LSApplicationQueriesSchemes":i%4==0 ? [name] : ["x"],
      "CFBundleURLTypes":[["CFBundleURLSchemes":i%4==1 ? [name.uppercased()] : ["example"]]]]
    let reference=Stock.allowedURL(text,in:info)
    let linked=SessionView.allowedURL(text,in:info)
    verify(reference==linked,"URL mismatch \(i) \(text.debugDescription) \(info)")
    var words=prefix
    let raw=i%3==0 ? UInt32(next()) : boundary[next()%boundary.count]
    words.append((58,raw))
    words.append((59,0))
    switch i%8 {
    case 0: words.removeAll()
    case 1: words.removeLast()
    case 2: words[0].0=UInt32((i/8)%256)
    case 3: words[words.count-1].0=UInt32((i/8)%256)
    case 4: words[1].0=UInt32((i/8)%256)
    case 5: words=[(57,0)]
    default: break
    }
    app.opened.removeAll(keepingCapacity:true)
    stock.openURLCommand(words[...])
    let urls=app.opened
    app.opened.removeAll(keepingCapacity:true)
    port.openURLCommand(words[...])
    verify(urls==app.opened,"command mismatch \(i) \(words)")
    opens+=urls.count
    checked+=1
  }
  print(checked,opens)
}
MainActor.assumeIsolated {compare(Int(CommandLine.arguments[1])!)}

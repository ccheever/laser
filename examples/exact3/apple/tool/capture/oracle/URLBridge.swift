
// The stock harness supplies SessionView, UIApplication and the test cases.
func loan<R>(_ string:String, _ use:(LaserSliceU8)->R)->R {
  var utf8 = string
  return utf8.withUTF8 { use(LaserSliceU8(ptr: $0.baseAddress, len: UInt32($0.count))) }
}
extension SessionView {
  @MainActor static func allowedURL(_ text:String, in info:[String:Any])->URL? {
    let url=URL(string:text)
    let scheme=url?.scheme?.lowercased() ?? ""
    var entries=info["LSApplicationQueriesSchemes"] as? [String] ?? []
    for type in info["CFBundleURLTypes"] as? [[String: Any]] ?? [] {
      entries += type["CFBundleURLSchemes"] as? [String] ?? []
    }
    var choice:UInt32=0
    loan(scheme) { name in
      let found=entries.contains { entry in
        var same=false
        loan(entry.lowercased()) { member in
          precondition(laser_at_url_declared(name,member,&same)==0)
        }
        return same
      }
      loan(text) { value in precondition(laser_at_url_policy(value,name,url?.scheme != nil,found,&choice)==0) }
    }
    switch choice {
    case 2: return URL(string:UIApplication.openSettingsURLString)
    case 1: return url
    default: return nil
    }
  }
  @MainActor func openURLCommand(_ words:ArraySlice<(UInt32,UInt32)>) {
    let flat=words.flatMap { [$0.0,$0.1] }
    var values=Array(repeating:UInt32(0),count:max(0,words.count-2))
    var accepted=false
    flat.withUnsafeBufferPointer { src in
      values.withUnsafeMutableBufferPointer { dst in
        precondition(laser_at_url_command(LaserSliceU32(ptr:src.baseAddress,len:UInt32(src.count)),
          LaserMutSliceU32(ptr:dst.baseAddress,len:UInt32(dst.count)),&accepted)==0)
      }
    }
    if !accepted {return}
    let text=String(String.UnicodeScalarView(values.map {Unicode.Scalar($0)!}))
    guard let url=Self.allowedURL(text,in:Bundle.main.infoDictionary ?? [:]) else {return}
    UIApplication.shared.open(url) { _ in }
  }
}

const mod = new WebAssembly.Module(require("node:fs").readFileSync(process.argv[2]))
const names = WebAssembly.Module.exports(mod).map(x=>x.name)
const surface = names.filter(n=>n.startsWith("webdevice_") || n.startsWith("fixture"))
for (const name of ["make","attach","resize","detach","recover","submit","adapter","poll","lost","generation","pending","uploaded"]) {
  if (!surface.includes("webdevice_"+name)) throw Error(name)
}
console.log(JSON.stringify(surface))

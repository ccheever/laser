// Compile for validation and reflection only. Do not instantiate the module
// or run its start function in the build-only check.
import { readFileSync } from "node:fs";

const module = new WebAssembly.Module(readFileSync(process.argv[2]));
const names = WebAssembly.Module.exports(module)
  .filter(entry => entry.kind === "function")
  .map(entry => entry.name);
console.log(JSON.stringify(names));

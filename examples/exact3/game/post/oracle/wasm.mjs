// Clang passes each (pointer, length) aggregate by address.
import fs from "node:fs";
import assert from "node:assert/strict";
const {instance} = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]));
const w = instance.exports;
const at = w.memory.grow(1) * 65536;
const result = at + 32;
const data = at + 64;
const bytes = new DataView(w.memory.buffer);
const u32 = p => bytes.getUint32(p, true);
function f32(bits) {
  bytes.setUint32(at + 16, bits, true);
  return bytes.getFloat32(at + 16, true);
}
function run(fn, args, length = 0) {
  if (length) {
    bytes.setUint32(at, data, true);
    bytes.setUint32(at + 4, length, true);
    args.push(at);
  }
  const call = w["laser_gp_" + fn];
  assert.equal(call.length, args.length + 1, fn);
  assert.equal(call(...args, result), 0, fn);
}
function compare(values, p = data) {
  values.forEach((v, i) => assert.equal(u32(p + i * 4), v));
}
const totals = {};
for (const line of fs.readFileSync("oracle/vectors", "utf8").trim().split("\n")) {
  const [op, ...args] = line.split(" ");
  const a = args.map(Number);
  totals[op] = (totals[op] || 0) + 1;
  switch (op) {
    case "declarations": {
      run("validate", a.slice(0,4));
      if (u32(result) === 0) {
        run("minimum",[256,a[5],a[4]]);
        run("finish",[a[2],Number(a[1]>0),u32(result)]);
      }
      assert.equal(u32(result),a[6]);
      break;
    }
    case "tone":
      for (let j = 0; j < 3; j++) {
        run("tone", [j, f32(a[0])]);
        if (Number.isNaN(f32(a[j+1]))) assert.ok(Number.isNaN(bytes.getFloat32(result, true)));
        else assert.equal(u32(result), a[j+1]);
      }
      break;
    case "agx":
      run("agx", a.slice(0, 6).map(f32), 3);
      assert.equal(bytes.getUint8(result), 1);
      compare(a.slice(6));
      break;
    case "values":
      run("values", a.slice(0, 3), 25);
      assert.equal(u32(result), a[3]);
      compare(a.slice(4, 4 + a[3]));
      break;
    case "steps":
      run("step", a.slice(0, 3), 10);
      assert.equal(bytes.getUint8(result), 1);
      compare(a.slice(3));
      break;
    case "preset": {
      run("preset", [a[0],a[3]], 27);
      const shadow = at + 512;
      const arg = at + 544;
      bytes.setUint32(shadow, arg, true);
      bytes.setUint32(shadow + 4, 9, true);
      if (a[1] >= 4) {
        run("values", [8, 0, 0, shadow]);
        run("edit", [8, shadow], 27);
      }
      if (a[1] !== 0 && a[1] !== 4) {
        bytes.setUint32(shadow + 4, 0, true);
        run("edit", [[0,6,7,0,8,8][a[1]], shadow], 27);
      }
      compare([a[2]], data + 104);
      compare(a.slice(3,8), data + 52);
      compare(a.slice(8,12), data + 88);
      compare([a[12]], data + 84);
      compare(a.slice(13,16));
      compare(a.slice(16,19), data + 72);
      compare([a[19]], data + 12);
      break;
    }
    default: throw new Error(op);
  }
}
console.log(JSON.stringify(totals));

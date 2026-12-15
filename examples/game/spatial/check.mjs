for (const path of process.argv.slice(2)) {
  const { instance } = await WebAssembly.instantiate(await Bun.file(path).arrayBuffer(), {});
  const mask = instance.exports.space_ties();
  const signs = instance.exports.space_checks();
  console.log(path, 'Rust zero signs', mask & 15, 'K zero signs', mask >>> 4, 'zero sign differences', signs);
  if (signs || (mask & 15) !== (mask >>> 4)) process.exitCode = 1;
}

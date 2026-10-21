#!/usr/bin/env node
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium } from 'playwright';

const root = dirname(fileURLToPath(import.meta.url));
const out = join(root, 'generated');
const logs = join(out, 'logs');
mkdirSync(logs, { recursive: true });
const sdk = join(root, '.tools/moonbit');
const moon = join(sdk, 'bin/moon');
assert.ok(existsSync(moon), 'Run npm run bootstrap first');
const env = { ...process.env, MOON_HOME: sdk, PATH: `${sdk}/bin:${process.env.PATH}` };
const measurements = { startedAt: new Date().toISOString(), commands: [], artifacts: {}, targets: {}, notes: [] };

function command(name, executable, args) {
  const started = performance.now();
  const result = spawnSync(executable, args, { cwd: root, env, encoding: 'utf8', timeout: 60_000, maxBuffer: 8 * 1024 * 1024 });
  const elapsedMs = performance.now() - started;
  const logPath = join(logs, `${name}.log`);
  if (existsSync(logPath)) copyFileSync(logPath, join(logs, `${name}-${Date.now()}.log`));
  writeFileSync(logPath, `${result.stdout ?? ''}${result.stderr ?? ''}${result.error ? `\n${result.error.stack}` : ''}`);
  measurements.commands.push({ name, executable: executable === moon ? 'moon' : executable, args, elapsedMs, status: result.status });
  console.log(`${name}: ${elapsedMs.toFixed(1)} ms, exit ${result.status}`);
  assert.equal(result.status, 0, `${name} failed; see generated/logs/${name}.log`);
  return result.stdout;
}
function save() { writeFileSync(join(out, 'results.json'), JSON.stringify(measurements, null, 2) + '\n'); }
function artifact(path) {
  const data = readFileSync(join(root, path));
  return { path, bytes: data.length, sha256: createHash('sha256').update(data).digest('hex') };
}
function checkResult(actual, fixture) {
  if (fixture.expected) assert.deepEqual(actual, fixture.expected, fixture.name);
  else {
    assert.equal(actual.ok, false, fixture.name);
    const allowed = fixture.error === 'unsupported' ? ['unsupported'] : ['invalid', 'limit'];
    assert.ok(allowed.includes(actual.error.code), `${fixture.name}: ${actual.error.code}`);
    assert.ok(actual.error.message.length > 0, fixture.name);
  }
}

async function main() {
  measurements.toolchain = command('toolchain', moon, ['version', '--all']);
  measurements.node = process.version;
  command('fixtures', 'python3', ['fixtures.py']);
  const manifest = JSON.parse(readFileSync(join(out, 'fixtures/manifest.json'), 'utf8'));
  measurements.fixtureCounts = { total: manifest.fixtures.length, valid: manifest.fixtures.filter(f => f.expected).length, skipped: manifest.skipped };
  // Generated independent-oracle tests execute the same core on all three targets.
  // Keep generated literal lines short: a diagnostic should not print megabytes of fixture data.
  const literal = text => {
    if (text.length < 180) return JSON.stringify(text);
    // JavaScript slice indexes UTF-16 units; splitting a surrogate pair creates an
    // invalid MoonBit source escape. Chunk by Unicode scalar value instead.
    const points = Array.from(text);
    return '[' + Array.from({ length: Math.ceil(points.length / 1024) }, (_, i) => JSON.stringify(points.slice(i * 1024, (i + 1) * 1024).join(''))).join(',\n    ') + '].join("")';
  };
  const tests = manifest.fixtures.map((fixture) => {
    const hex = readFileSync(join(out, 'fixtures', fixture.path)).toString('hex');
    const body = fixture.expected
      ? `let expected_text = ${literal(JSON.stringify(fixture.expected))}\n  let expected = @json.parse(expected_text[:])\n  assert_true(actual == expected)`
      : `assert_true(fixture_field(actual, "ok") == Json::boolean(false))\n  let code = fixture_field(fixture_field(actual, "error"), "code")\n  assert_true(code == Json::string(${JSON.stringify(fixture.error === 'unsupported' ? 'unsupported' : 'invalid')})${fixture.error === 'unsupported' ? '' : ' || code == Json::string("limit")'})`;
    return `///|\ntest ${JSON.stringify(fixture.name)} {\n  let hex_text : String = ${literal(hex)}\n  let actual_text = inspect_hex(hex_text)\n  let actual = @json.parse(actual_text[:])\n  ${body}\n}\n`;
  }).join('\n');
  rmSync(join(root, 'src/fixtures_generated_test.mbt'), { force: true });
  writeFileSync(join(root, 'src/fixtures_generated_wbtest.mbt'), `fn fixture_field(value : Json, key : String) -> Json {\n  match value { Object(obj) => obj.get(key).unwrap(); _ => abort("expected object") }\n}\n` + tests);
  for (const target of ['js', 'wasm-gc', 'native']) {
    command(`test-${target}`, moon, ['test', '--target', target]);
  }
  command('build-js-release', moon, ['build', '--target', 'js', '--release']);
  command('build-wasm-release', moon, ['build', '--target', 'wasm-gc', '--release']);
  const declarationBase = join(root, '_build/js/release/build');
  copyFileSync(join(declarationBase, 'moonbit-sqlite.d.ts'), join(root, 'web/moonbit-reader.d.ts'));
  copyFileSync(join(declarationBase, 'moonbit.d.ts'), join(root, 'web/moonbit.d.ts'));
  command('typescript', join(root, 'node_modules/.bin/tsc'), ['-p', 'tsconfig.json', '--pretty', 'false']);
  const jsPath = '_build/js/release/build/moonbit-sqlite.js';
  const wasmPath = '_build/wasm-gc/release/build/moonbit-sqlite.wasm';
  measurements.artifacts.js = artifact(jsPath);
  measurements.artifacts.wasm = artifact(wasmPath);
  for (const [from, to] of [[jsPath, 'moonbit-reader.js'], [wasmPath, 'moonbit-reader.wasm']]) {
    copyFileSync(join(root, from), join(out, 'web', to));
  }
  copyFileSync(join(root, 'web/index.html'), join(out, 'web/index.html'));
  const cliFixture = join(out, 'fixtures/primitives.sqlite');
  const cliJs = command('cli-js', process.execPath, ['inspect.mjs', cliFixture, 'js']);
  const cliWasm = command('cli-wasm', process.execPath, ['inspect.mjs', cliFixture, 'wasm']);
  assert.deepEqual(JSON.parse(cliJs), JSON.parse(cliWasm));
  const generatedDeclaration = join(root, '_build/js/release/build/moonbit-sqlite.d.ts');
  if (existsSync(generatedDeclaration)) copyFileSync(generatedDeclaration, join(out, 'moonbit-reader.generated.d.ts'));
  const bindings = await import(pathToFileURL(join(root, jsPath)));
  const { createReader, decodeResult, loadWasmReader, toHex } = await import(pathToFileURL(join(out, 'web/reader.js')));
  const js = createReader({ kind: 'bytes', inspect: bindings.inspect_bytes });
  const wasm = await loadWasmReader(readFileSync(join(root, wasmPath)));
  for (const [name, reader] of [['node-js', js], ['node-wasm', wasm]]) {
    for (const fixture of manifest.fixtures) checkResult(reader.read(readFileSync(join(out, 'fixtures', fixture.path))), fixture);
    measurements.targets[name] = { fixturesPassed: manifest.fixtures.length };
  }
  for (const value of ['{}', '{"ok":true}', '{"ok":false,"error":{"code":"oops","message":""}}', '{"ok":false,"error":{"code":["invalid"],"message":"bad code type"}}']) {
    assert.throws(() => decodeResult(value), TypeError);
  }
  assert.throws(() => decodeResult('invalid JSON'), SyntaxError);
  // Seeded mutations establish bounded failure behavior, not full integrity validation.
  const base = readFileSync(join(out, 'fixtures/mutation-base.sqlite'));
  let seed = 0x51c17e;
  for (let i = 0; i < 500; i++) {
    const data = Uint8Array.from(base);
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const position = seed % data.length;
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    data[position] ^= (seed & 255) || 1;
    const result = js.read(data);
    assert.equal(typeof result.ok, 'boolean');
    if (i < 50) assert.deepEqual(wasm.read(data), result, `mutation ${i}`);
  }
  measurements.mutations = { js: 500, crossTarget: 50, seed: '0x51c17e' };
  assert.equal(js.read(new Uint8Array(16 * 1024 * 1024 + 1)).error.code, 'limit');
  const benchmarkFixture = manifest.fixtures.find(f => f.name === 'dense');
  assert.ok(benchmarkFixture, 'dense interior-page benchmark fixture exists');
  const bytes = readFileSync(join(out, 'fixtures', benchmarkFixture.path));
  const preencoded = toHex(bytes);
  function sample(fn) {
    for (let i = 0; i < 5; i++) fn();
    const samples = [];
    for (let i = 0; i < 25; i++) { const start = performance.now(); fn(); samples.push(performance.now() - start); }
    samples.sort((a, b) => a - b);
    return { samplesMs: samples, medianMs: samples[12], p95Ms: samples[23] };
  }
  const wasmInstance = (await WebAssembly.instantiate(readFileSync(join(root, wasmPath)), {}, { builtins: ['js-string'], importedStringConstants: '_' })).instance;
  measurements.runtime = {
    fixture: benchmarkFixture.name, inputBytes: bytes.length,
    jsReadIncludingValidation: sample(() => js.read(bytes)),
    wasmReadIncludingHexAndValidation: sample(() => wasm.read(bytes)),
    jsCoreIncludingJsonSerialization: sample(() => bindings.inspect_bytes(bytes)),
    wasmCoreIncludingHexDecodeAndJsonSerialization: sample(() => wasmInstance.exports.inspect_hex(preencoded)),
  };
  measurements.notes.push('Warm single-process microbenchmarks; JS receives bytes, Wasm currently receives hex. No native performance baseline, peak-memory measurement, or controlled agent comparison.');
  // Browser integration is local and uses a fresh headless profile, never the user's session.
  const server = createServer((request, response) => {
    const url = new URL(request.url, 'http://localhost');
    const directory = url.pathname.startsWith('/fixtures/') ? join(out, 'fixtures') : join(out, 'web');
    const relative = url.pathname.startsWith('/fixtures/') ? url.pathname.slice('/fixtures/'.length) : url.pathname === '/' ? 'index.html' : url.pathname.slice(1);
    const path = resolve(directory, relative);
    if (!path.startsWith(directory + '/') || !existsSync(path) || !statSync(path).isFile()) { response.writeHead(404).end(); return; }
    const type = path.endsWith('.js') ? 'text/javascript' : path.endsWith('.html') ? 'text/html' : path.endsWith('.wasm') ? 'application/wasm' : 'application/octet-stream';
    response.writeHead(200, { 'Content-Type': type }).end(readFileSync(path));
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  let browser;
  try {
    const chrome = process.env.CHROME_PATH ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
    browser = await chromium.launch(existsSync(chrome) ? { executablePath: chrome, headless: true } : { headless: true });
    const page = await browser.newPage();
    const browserErrors = [];
    page.on('pageerror', error => browserErrors.push(error.message));
    await page.goto(`http://127.0.0.1:${server.address().port}`);
    await page.waitForFunction(() => document.querySelector('#status').textContent.includes('Ready.'));
    const results = await page.evaluate(async fixtures => {
      const { createReader, loadWasmReader } = await import('/reader.js');
      const { inspect_bytes } = await import('/moonbit-reader.js');
      const js = createReader({ kind: 'bytes', inspect: inspect_bytes });
      const wasm = await loadWasmReader(await (await fetch('/moonbit-reader.wasm')).arrayBuffer());
      const observations = [];
      for (const fixture of fixtures) {
        const data = new Uint8Array(await (await fetch(`/fixtures/${fixture.path}`)).arrayBuffer());
        observations.push({ name: fixture.name, js: js.read(data), wasm: wasm.read(data) });
      }
      return observations;
    }, manifest.fixtures.map(({ name, path }) => ({ name, path })));
    for (const [index, result] of results.entries()) {
      checkResult(result.js, manifest.fixtures[index]); checkResult(result.wasm, manifest.fixtures[index]);
    }
    await page.locator('#file').setInputFiles(join(out, 'fixtures/primitives.sqlite'));
    await page.waitForFunction(() => document.querySelector('#output').textContent.includes('values_table'));
    assert.deepEqual(browserErrors, []);
    measurements.browser = { version: browser.version(), fixturesPerTarget: results.length, targets: ['js', 'wasm-gc'], filePickerSmoke: true, errors: browserErrors };
    await page.screenshot({ path: join(out, 'demo.png'), fullPage: true });
  } finally {
    if (browser) await browser.close();
    await new Promise(resolve => server.close(resolve));
  }
  command('clean-package', moon, ['clean']);
  command('build-js-clean-package', moon, ['build', '--target', 'js', '--release']);
  command('build-wasm-clean-package', moon, ['build', '--target', 'wasm-gc', '--release']);
  command('build-js-noop', moon, ['build', '--target', 'js', '--release']);
  const source = join(root, 'src/reader.mbt');
  const original = readFileSync(source, 'utf8');
  try {
    assert.ok(original.includes('not a SQLite 3 database'));
    writeFileSync(source, original.replace('not a SQLite 3 database', 'not a SQLite format 3 database'));
    command('build-js-diagnostic-edit', moon, ['build', '--target', 'js', '--release']);
  } finally { writeFileSync(source, original); }
  command('build-js-restored', moon, ['build', '--target', 'js', '--release']);
  const sourceFiles = ['moon.mod', 'src/moon.pkg', 'src/reader.mbt', 'src/reader_wbtest.mbt', 'web/reader.ts', 'web/demo.ts', 'web/index.html', 'tsconfig.json', 'package.json', 'package-lock.json', 'fixtures.py', 'run.mjs', 'bootstrap.py', 'inspect.mjs', 'generated/fixtures/manifest.json'];
  measurements.sources = sourceFiles.map(artifact);
  measurements.finishedAt = new Date().toISOString();
  save();
  console.log(`All ${manifest.fixtures.length} fixtures pass on MoonBit JS/Wasm/native tests and Node/Chrome JS/Wasm adapters; 500 seeded mutations passed.`);
}

try { await main(); } catch (error) { measurements.failure = String(error.stack); save(); console.error(error); process.exitCode = 1; }

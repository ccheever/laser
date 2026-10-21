// @ref LLP 0001.016#46-generated-interfaces-loading-replacement-and-replay — fresh independent oracle.
import fs from 'node:fs';

function expression(source, x, fields) {
  // A separate token interpreter: it does not run Python's emitted code or use its keys.
  const tokens = source.match(/state\.(?:count|salt)|x|[0-9]+|[+*()-]/g) ?? [];
  if (tokens.join('') !== source.replace(/\s+/g, '')) throw Error('unrecognized source');
  let position = 0;
  function atom() {
    const token = tokens[position++];
    if (token === '-') return -atom();
    if (token === '(') {
      const value = sum();
      if (tokens[position++] !== ')') throw Error('missing parenthesis');
      return value;
    }
    if (token === 'x') return x;
    if (token?.startsWith('state.')) return fields[token.slice(6)];
    if (/^[0-9]+$/.test(token ?? '')) return Number(token);
    throw Error('missing operand');
  }
  function product() {
    let value = atom();
    while (tokens[position] === '*') { position++; value *= atom(); }
    return value;
  }
  function sum() {
    let value = product();
    while (tokens[position] === '+' || tokens[position] === '-') {
      const operator = tokens[position++];
      const right = product();
      value = operator === '+' ? value + right : value - right;
    }
    return value;
  }
  const result = sum();
  if (position !== tokens.length || !Number.isSafeInteger(result)) throw Error('bad expression');
  return result;
}

function inspect(module) {
  const issues = [];
  if (module.interface.input !== 'i32') issues.push('input');
  if (module.interface.output !== 'i32') issues.push('output');
  if (module.interface.effects.length) issues.push('effects');
  const retained = module.retained;
  const compatible = retained.schema === module.schema &&
    retained.layout.length === module.layout.length &&
    retained.layout.every((field, i) => field === module.layout[i]);
  if (issues.length) return {check: issues, outputs: null, execution: null, test_pass: null, state_admitted: compatible};
  // Reconstruct named values from fresh physical storage, rather than replacing source offsets.
  const storage = module.layout.map(field => module.initial[field]);
  const fields = Object.fromEntries(module.layout.map((field, i) => [field, storage[i]]));
  const outputs = module.tests.inputs.map(x => expression(module.bodies[module.dispatch], x, fields));
  const execution = [-5, 23].map(x => expression(module.bodies[module.dispatch], x, fields));
  return {check: issues, outputs, execution, test_pass: outputs.every((value, i) => value === module.tests.expected[i]),
          state_admitted: compatible};
}

const input = JSON.parse(fs.readFileSync(0, 'utf8'));
const records = [];
for (const sequence of input) {
  for (const [revision, snapshot] of sequence.revisions.entries()) {
    const wall = process.hrtime.bigint();
    const cpu = process.cpuUsage();
    const answers = Object.fromEntries(Object.entries(snapshot.modules).map(([name, module]) => [name, inspect(module)]));
    const used = process.cpuUsage(cpu);
    records.push({sequence: sequence.sequence, revision, answers,
      wall_ns: Number(process.hrtime.bigint() - wall), cpu_ns: (used.user + used.system) * 1000,
      checked: Object.keys(answers).length, executed: Object.values(answers).filter(a => a.outputs !== null).length});
  }
}
// Hand-calculated anchor independent of fixture arithmetic and either cache implementation.
if (records[0].answers.m0.outputs.join(',') !== '130,134,152') throw Error('independent anchor failed');
process.stdout.write(JSON.stringify({pid: process.pid, records, anchor: 'm0 sequence 0 baseline: [130,134,152]'}));

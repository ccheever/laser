// Inputs and fflate's unmodified bundled Unzlib precede this file in a generated script.
(function () {
  var now = typeof benchNow === 'function' ? benchNow : function () { return performance.now() * 1000000; };
  var say = typeof print === 'function' ? print : function (s) { console.log(s); };
  var messages = BENCH.messages.map(function (m) {
    return { wire: new Uint8Array(m.wire), plain: new Uint8Array(m.plain), ns: 0 };
  });
  var initialization = 0;
  function pass(timed) {
    var chunks = [], made = 0;
    var begin = now();
    var stream = new Unzlib(function (chunk) { chunks.push(chunk); made += chunk.length; });
    if (timed) initialization += now() - begin;
    for (var i = 0; i < messages.length; i++) {
      var m = messages[i]; chunks = []; made = 0;
      var start = now();
      if (BENCH.schedule === 'whole') stream.push(m.wire, false);
      else {
        // live.ts: initial mapper pushes 64 bytes until 64 KiB output; digest pushes 1 KiB.
        for (var at = 0; at < m.wire.length;) {
          var end = Math.min(m.wire.length, at + (made < 65536 ? 64 : 1024));
          stream.push(m.wire.subarray(at, end), false); at = end;
        }
      }
      var elapsed = now() - start;
      if (made !== m.plain.length) throw new Error('output length: ' + i + ' ' + made);
      var p = 0;
      for (var j = 0; j < chunks.length; j++) for (var k = 0; k < chunks[j].length; k++) {
        if (chunks[j][k] !== m.plain[p++]) throw new Error('byte mismatch: ' + i);
      }
      if (timed) m.ns += elapsed;
    }
  }
  pass(false);
  // Calibration includes verification, but only decoder time is reported.
  var calibration = now(); pass(false); calibration = now() - calibration;
  var reps = Math.max(2, Math.min(512, Math.ceil(120000000 / Math.max(1, calibration))));
  for (var rep = 0; rep < reps; rep++) pass(true);
  for (var i = 0; i < messages.length; i++) say(JSON.stringify({ index: i, reps: reps,
    ns: messages[i].ns / reps, bytes: messages[i].plain.length, initialization_ns: initialization / reps }));
})();

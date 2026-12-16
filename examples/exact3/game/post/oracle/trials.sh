set -euo pipefail
python3 oracle/replay.py >"$W/replay"
cat "$W/post.lsrk" oracle/private.lsrk "$W/replay" >"$W/test.lsrk"
"$LASER" test "$W/test.lsrk" --native-timeout-ms 3600000 --json | tee "$W/test"
# Independently corrupt each group. Require every named replay to fail.
sed -e 's/let a: f32=2\.51/let a: f32=2.61/' -e 's/0.84247906/0.44247906/' \
    -e 's/0.72)/0.71)/' -e 's/if mode>=2/if mode>=3/' \
    -e 's/dst\[9\]=3/dst[9]=2/' -e 's/if reads>4/if reads>5/' \
    -e 's/payload\[260\]=1/payload[260]=0/' -e 's/if coverage: row\[5\]=1/if coverage: row[5]=0/' \
    -e 's/if target_linear: variant+=1/if target_linear: variant+=2/' \
    -e 's/let total=as_u64(packets.len)/let total=1+as_u64(packets.len)/' \
    "$W/test.lsrk" >"$W/bad.lsrk"
if "$LASER" test "$W/bad.lsrk" --native-timeout-ms 3600000 --json >"$W/bad"; then exit 1; fi

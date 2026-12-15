#!/bin/sh
# join.sh NAME: writes NAME.lsr, the standard sources this port uses followed
# by NAME.lsrk lowered. A build for a target takes one standalone source.
shared=$(dirname "$0")
. "$shared/env.sh"
cat "$std/sha256.lsr" "$std/utf8.lsr" >"$1.lsr"
"$LASER" lower-k "$1.lsrk" >>"$1.lsr"

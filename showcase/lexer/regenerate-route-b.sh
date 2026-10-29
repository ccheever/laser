#!/bin/sh
# @ref LLP 0002.003#34-producers — regenerate the inline, promotion and cleanup inputs from tracked producers.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
exec "$root/validator-clean/regenerate.sh"

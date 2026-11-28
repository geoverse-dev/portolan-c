#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
runner="git+https://github.com/geoverse-dev/portolan-conformance.git@0f7f1b1c20be80e7705b2fe1a6e32b6ef26379a9"
adapter="env LD_LIBRARY_PATH=$root/target/release $root/build/conformance-adapter"
report_dir=${PORTOLAN_REPORT_DIR:-"$(mktemp -d)"}

for profile in read resource-resolution compatibility metadata-validation write; do
    uvx --from "$runner" portolan-conformance run \
        --profile "$profile" \
        --adapter "$adapter" \
        --report "$report_dir/$profile.json"
done

printf 'Conformance reports: %s\n' "$report_dir"

#!/bin/sh
# Run from comparison/. Keep third-party sources and binaries out of the crate.
set -eu
mkdir -p target
if [ ! -d target/fzy ]; then
    git clone --quiet --depth 1 --branch v1.1 https://github.com/jhawthorn/fzy target/fzy
fi
test "$(git -C target/fzy rev-parse HEAD)" = d811eaf9d73593f8293a73f98a17b36f016873e6
cp target/fzy/src/config.def.h target/fzy/config.h
cd native
go build -mod=readonly -o ../target/native .

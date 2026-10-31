#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
umask 077
fail() { printf '%s\n' "oox-staged-verify: $1" >&2; exit 1; }
if [ "${1-}" = --help ] && [ "$#" -eq 1 ]; then
    printf '%s\n' 'usage: oox-staged-verify <image-directory> <trusted-manifest-sha256> <trusted-receipt-sha256> <trusted-inventory-sha256>'
    exit 0
fi
[ "$#" -eq 4 ] || fail 'expected image and three independent trusted digests'
image=$1 manifest=$2 receipt=$3 inventory=$4
for pin in "$manifest" "$receipt" "$inventory"; do
    [ "${#pin}" -eq 64 ] || fail 'trusted digests must be 64 lowercase hex characters'
    case "$pin" in *[!0-9a-f]*) fail 'trusted digests must be 64 lowercase hex characters' ;; esac
done
case "$image" in /*) ;; *) image="$PWD/$image" ;; esac
while [ "$image" != / ] && [ "${image%/}" != "$image" ]; do image=${image%/}; done
root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
for tool in program tree-snapshot signal-exec; do
    [ -f "$root/$tool" ] && [ ! -L "$root/$tool" ] && [ -x "$root/$tool" ] || fail 'trusted verifier installation is unavailable'
done
case "$(uname -s)" in Darwin) platform=darwin ;; Linux) platform=linux ;; *) fail 'unsupported platform' ;; esac
case "$(uname -m)" in arm64|aarch64) architecture=arm64 ;; x86_64) architecture=x64 ;; *) fail 'unsupported architecture' ;; esac
scratch=$(/usr/bin/mktemp -d /tmp/oox-staged-verify.XXXXXXXX)
trap '/bin/rm -rf "$scratch"' 0
child= cancellation= starting=0
stop() {
    [ -n "$cancellation" ] || cancellation="$1:$2"
    if [ -z "$child" ]; then
        [ "$starting" -eq 1 ] && return 0
        exit "${cancellation%%:*}"
    fi
    trap '' HUP INT TERM
    kill -s "${cancellation#*:}" "$child" 2>/dev/null || :
    wait "$child" 2>/dev/null || :
    exit "${cancellation%%:*}"
}
trap 'stop 129 HUP' HUP
trap 'stop 130 INT' INT
trap 'stop 143 TERM' TERM
invoke() {
    [ -z "$cancellation" ] || exit "${cancellation%%:*}"
    starting=1
    /usr/bin/env -i "$root/signal-exec" "$@" > "$scratch/output" 2> "$scratch/errors" &
    child=$!
    starting=0
    [ -z "$cancellation" ] || stop "${cancellation%%:*}" "${cancellation#*:}"
    if wait "$child"; then :; else fail 'native verification operation failed'; fi
    child=
    [ ! -s "$scratch/errors" ] || fail 'native verification returned diagnostics'
}
printf '\n' > "$scratch/ack"
check() {
    invoke "$root/program" --resource-profile compiler --config platform "$platform" --config architecture "$architecture" "$@"
    /usr/bin/cmp -s "$scratch/output" "$scratch/ack" || fail 'invalid native acknowledgement'
}
invoke "$root/tree-snapshot" "$image"
/bin/cp "$scratch/output" "$scratch/before"
check --config operation verify-layout --source directory.snapshot "$scratch/before"
check --config operation verify-inventory --config expected "$manifest" --config inventory "$inventory" --source manifest "$image/manifest.json"
for path in bin/oox bin/oox-native bin/oox-capture bin/oox-body bin/oox-backend share/bootstrap-verification.json \
    share/pipeline.c share/pipeline.ooxbc share/capture.c share/capture.ooxbc share/body.c share/body.ooxbc share/backend.c share/backend.ooxbc \
    src/oox-compiler-pipeline.oox src/oox-compiler-capture.oox src/oox-compiler-body.oox src/oox-captured-compiler.oox src/oox-captured-bytecode.oox src/oox-source-collector.oox \
    src/compiler/ooxc.oox src/runtime/native-compiler-pipeline.oox src/runtime/native-pipeline-build.oox src/runtime/native-compiler-backend.oox src/runtime/native-staged-backend.oox \
    src/runtime/native-c.oox src/runtime/compiler-stage-receipt.oox src/runtime/import-graph.oox src/runtime/source-path.oox src/runtime/source-syntax.oox src/runtime/json-syntax-parser.oox src/runtime/json-string-codec.oox; do
    check --config operation verify-file-mode --config selected "$path" --config expected "$manifest" --config inventory "$inventory" \
        --source manifest "$image/manifest.json" --asset "$path" "$image/$path"
done
check --config operation verify-evidence --config receipt "$receipt" --config inventory "$inventory" --source manifest "$image/share/bootstrap-verification.json"
invoke "$root/tree-snapshot" "$image"
/bin/cp "$scratch/output" "$scratch/after"
check --config operation verify-layout --source directory.snapshot "$scratch/after"
/usr/bin/cmp -s "$scratch/before" "$scratch/after" || fail 'image metadata changed during verification'
[ -z "$cancellation" ] || exit "${cancellation%%:*}"
printf '%s\n' 'native image snapshots verified'

#!/bin/sh
set -eu
umask 077
[ "$(uname -s)" = Linux ] || { printf '%s\n' 'Linux native check requires Linux' >&2; exit 1; }
usage() {
  printf '%s\n' 'usage: linux-native-check.sh <new-evidence-directory> [--expect-arch x64|arm64] [--fd-limit 16..1024] [--address-space-mib 64..4096] [--cpu-seconds 1..190] [--build-optimization O1|O2]' >&2
  exit 64
}
[ "$#" -ge 1 ] || usage
output=$1
shift
expected_arch=
fd_limit=
address_space_mib=
cpu_seconds=
build_optimization=
while [ "$#" -gt 0 ]; do
  [ "$#" -ge 2 ] || usage
  case "$1" in
    --build-optimization)
      [ -z "$build_optimization" ] || usage
      case "$2" in O1|O2) build_optimization=$2 ;; *) usage ;; esac
      ;;
    --expect-arch)
      [ -z "$expected_arch" ] || usage
      case "$2" in x64|arm64) expected_arch=$2 ;; *) usage ;; esac
      ;;
    --fd-limit)
      [ -z "$fd_limit" ] || usage
      case "$2" in ''|0*|*[!0-9]*) usage ;; esac
      [ "${#2}" -le 4 ] || usage
      [ "$2" -ge 16 ] && [ "$2" -le 1024 ] || usage
      fd_limit=$2
      ;;
    --address-space-mib)
      [ -z "$address_space_mib" ] || usage
      case "$2" in ''|0*|*[!0-9]*) usage ;; esac
      [ "${#2}" -le 4 ] || usage
      [ "$2" -ge 64 ] && [ "$2" -le 4096 ] || usage
      address_space_mib=$2
      ;;
    --cpu-seconds)
      [ -z "$cpu_seconds" ] || usage
      case "$2" in ''|0*|*[!0-9]*) usage ;; esac
      [ "${#2}" -le 3 ] || usage
      [ "$2" -ge 1 ] && [ "$2" -le 190 ] || usage
      cpu_seconds=$2
      ;;
    *) usage ;;
  esac
  shift 2
done
[ ! -e "$output" ] && [ ! -L "$output" ] || { printf '%s\n' 'evidence directory must not exist' >&2; exit 1; }
set --
[ -z "$expected_arch" ] || set -- --expect-arch "$expected_arch"
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
platform=$(node "$script_dir/native-platform-preflight.mjs" "$@")
test -s build/native-compiler.c
test -s build/native-driver.c
mkdir -- "$output" || { printf '%s\n' 'cannot create evidence directory exclusively; parent must exist' >&2; exit 1; }
printf '%s\n' "$platform" > "$output/platform.json"
run_gate() {
  gate=$1
  shift
  printf '%s\tstarted\n' "$gate" >> "$output/gates.tsv"
  if "$@"; then
    printf '%s\tpassed\t0\n' "$gate" >> "$output/gates.tsv"
  else
    status=$?
    printf '%s\tfailed\t%s\n' "$gate" "$status" >> "$output/gates.tsv"
    exit "$status"
  fi
}
node --version > "$output/toolchain.log"
/usr/bin/cc --version >> "$output/toolchain.log"
uname -a >> "$output/toolchain.log"
run_gate compiler-build /usr/bin/env -i /usr/bin/cc -std=c11 -O2 -B/usr/bin/ fixtures/native-empty-environment-compiler.c -o "$output/compiler-probe" > "$output/compiler-probe.log" 2>&1
run_gate compiler-execution /usr/bin/env -i "$output/compiler-probe" > "$output/compiler-probe-output.log"
run_gate compiler-output test "$(cat "$output/compiler-probe-output.log")" = 'native compiler environment probe'
run_gate script-tests node --test scripts/*.test.mjs > "$output/script-tests.log" 2>&1
set --
[ -z "$build_optimization" ] || set -- --build-optimization "$build_optimization"
run_gate seed-bootstrap node scripts/native-bootstrap-verify.mjs --export "$output/seed-image" "$@" > "$output/seed-bootstrap.json" 2> "$output/seed-bootstrap.err"
run_gate image-bootstrap node scripts/native-bootstrap-verify.mjs --from-image "$output/seed-image" --export "$output/compiler-image" "$@" > "$output/image-bootstrap.json" 2> "$output/image-bootstrap.err"
run_gate verifier-build sh scripts/build-native-image-verifier.sh "$output/compiler-image" "$output/verifier" > "$output/verifier-build.log" 2>&1
run_gate process node scripts/native-process-smoke.mjs "$output/compiler-image" > "$output/process.json" 2> "$output/process.err"
run_gate process-admission node scripts/native-process-admission-smoke.mjs "$output/compiler-image" > "$output/process-admission.json" 2> "$output/process-admission.err"
run_gate tcp node scripts/native-tcp-smoke.mjs "$output/compiler-image" > "$output/tcp.json" 2> "$output/tcp.err"
run_gate selection node scripts/repo-native-launcher-smoke.mjs "$output/compiler-image" "$output/verifier/oox-image-verify" > "$output/selection.json" 2> "$output/selection.err"
set --
[ -z "$fd_limit" ] || set -- "--fd-limit=$fd_limit"
[ -z "$address_space_mib" ] || set -- "$@" "--address-space-mib=$address_space_mib"
[ -z "$cpu_seconds" ] || set -- "$@" "--cpu-seconds=$cpu_seconds"
run_gate concurrent-soak node scripts/native-service-soak.mjs "$output/compiler-image" --concurrent --peak-resources "$@" > "$output/concurrent-soak.json" 2> "$output/concurrent-soak.err"
run_gate queued-shutdown node scripts/native-service-soak.mjs "$output/compiler-image" --queued-shutdown --peak-resources "$@" > "$output/queued-shutdown.json" 2> "$output/queued-shutdown.err"
run_gate completion node scripts/linux-native-evidence.mjs "$output" > "$output/completion.json" 2> "$output/completion.err"
printf '%s\n' 'Linux native check complete; package release and production acceptance are separate gates'

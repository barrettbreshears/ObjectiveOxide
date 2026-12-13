#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
umask 077

usage() {
    printf '%s\n' 'usage: oox [--project-root directory] {bytecode|compile|lower} input [--config key value]' '       oox [--project-root directory] build source new-directory [compiler options]' '       oox [--project-root directory] {run|serve} source [compiler options] [-- application grants]'
}
fail() { printf 'oox-pipeline: %s\n' "$1" >&2; exit 1; }
project=
if [ "${1-}" = --project-root ]; then
    [ "$#" -ge 3 ] || { usage >&2; exit 64; }
    project=$(CDPATH= cd -P -- "$2" && pwd -P) || fail 'project root is unavailable'
    shift 2
fi
if [ "${1-}" = --help ]; then usage; exit 0; fi
command=${1-}
case "$command" in bytecode|compile|lower|build|run|serve) ;; *) usage >&2; exit 64 ;; esac
[ "$#" -ge 2 ] || { usage >&2; exit 64; }
input=$2
shift 2
name=${input##*/}
case "$name" in ''|.|..) fail 'input must name a file' ;; esac
case "$input" in /*) ;; *) input="$PWD/$input" ;; esac
parent=$(CDPATH= cd -P -- "$(dirname "$input")" && pwd -P) || fail 'input directory is unavailable'
input="$parent/$name"
[ -f "$input" ] && [ ! -L "$input" ] || fail 'input must be a regular non-symlink file'
[ -n "$project" ] || project=$parent
if [ "$project" = / ]; then logical=${input#/}; else
    case "$input" in "$project"/*) logical=${input#"$project"/} ;; *) fail 'input is outside the project root' ;; esac
fi
root=$(CDPATH= cd -P -- "$(dirname "$0")/.." && pwd -P)
for stage in oox-native oox-capture oox-body oox-backend; do
    [ -f "$root/bin/$stage" ] && [ ! -L "$root/bin/$stage" ] && [ -x "$root/bin/$stage" ] || fail 'staged compiler executable is unavailable; no fallback'
done
output=
if [ "$command" = build ]; then
    [ "$#" -ge 1 ] || { usage >&2; exit 64; }
    output=$1; shift
    case "$output" in /*) ;; *) output="$PWD/$output" ;; esac
    [ ! -e "$output" ] && [ ! -L "$output" ] || fail 'build destination already exists'
    scratch=$(mktemp -d "$(dirname "$output")/.oox-pipeline.XXXXXXXX")
else
    scratch=$(mktemp -d /tmp/oox-pipeline-command.XXXXXXXX)
fi
TMPDIR=$scratch
export TMPDIR
trap 'rm -rf "$scratch"' 0
compiler_count=0
application_offset=0
profile_seen=0
scan_options() {
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --)
                case "$command" in run|serve) ;; *) usage >&2; exit 64 ;; esac
                application_offset=$((compiler_count + 1)); return ;;
            --config)
                [ "$#" -ge 3 ] || { usage >&2; exit 64; }
                compiler_count=$((compiler_count + 3)); shift 3 ;;
            --resource-profile)
                [ "$#" -ge 2 ] || { usage >&2; exit 64; }
                [ "$2" = compiler ] && [ "$profile_seen" -eq 0 ] || fail 'compiler profile is fixed'
                profile_seen=1; compiler_count=$((compiler_count + 2)); shift 2 ;;
            *) fail 'compiler options must be configuration grants; use --project-root for imports' ;;
        esac
    done
    application_offset=$compiler_count
}
scan_options "$@"
if [ "$command" = serve ]; then
    validate_serve() {
        skip=$application_offset
        while [ "$skip" -gt 0 ]; do shift; skip=$((skip - 1)); done
        listeners=0
        while [ "$#" -gt 0 ]; do
            case "$1" in
                --listen)
                    [ "$#" -ge 3 ] || { usage >&2; exit 64; }
                    listeners=$((listeners + 1)); shift 3 ;;
                --config|--secret|--source|--asset|--artifact|--output|--output-executable|--directory-new|--directory-read|--source-directory|--connection-bytes|--time-random)
                    [ "$#" -ge 3 ] || { usage >&2; exit 64; }; shift 3 ;;
                *) fail 'serve options must be grants; the service profile is fixed' ;;
            esac
        done
        [ "$listeners" -eq 1 ] || fail 'serve requires exactly one explicit listener after --'
    }
    validate_serve "$@"
fi
child=
cancellation=
stop() {
    [ -n "$cancellation" ] || cancellation="$1:$2"
    [ -n "$child" ] || return 0
    trap '' HUP INT TERM
    kill -s "${cancellation#*:}" "$child" 2>/dev/null || :
    wait "$child" 2>/dev/null || :
    exit "${cancellation%%:*}"
}
trap 'stop 129 HUP' HUP
trap 'stop 130 INT' INT
trap 'stop 143 TERM' TERM
run_child() {
    [ -z "$cancellation" ] || exit "${cancellation%%:*}"
    "$@" &
    child=$!
    [ -z "$cancellation" ] || stop "${cancellation%%:*}" "${cancellation#*:}"
    if wait "$child"; then status=0; else status=$?; fi
    child=
    [ -z "$cancellation" ] || exit "${cancellation%%:*}"
    return "$status"
}
native_stage() {
    mode=$1; stage_logical=$2; stage_input=$3; stage_output=$4; shift 4
    keep=$compiler_count; drop=$(($# - keep))
    if [ "$drop" -gt 0 ]; then
        while [ "$keep" -gt 0 ]; do set -- "$@" "$1"; shift; keep=$((keep - 1)); done
        while [ "$drop" -gt 0 ]; do shift; drop=$((drop - 1)); done
    fi
    remaining=$#
    while [ "$remaining" -gt 0 ]; do
        case "$1" in
            --config) set -- "$@" "$1" "$2" "$3"; shift 3; remaining=$((remaining - 3)) ;;
            --resource-profile) shift 2; remaining=$((remaining - 2)) ;;
        esac
    done
    if [ "$mode" = build-bytecode ]; then
        compiler=/usr/bin/cc
        case "$(/usr/bin/uname -s)" in
            Darwin) platform=darwin ;;
            Linux)
                platform=linux
                compiler=$(/usr/bin/env -i /usr/bin/readlink -e /usr/bin/cc) || fail 'system compiler resolution failed'
                case "$compiler" in /usr/bin/*) ;; *) fail 'resolved compiler must be in /usr/bin' ;; esac
                compiler_name=${compiler#/usr/bin/}
                case "$compiler_name" in ''|.|..|*[!A-Za-z0-9_.+-]*) fail 'invalid resolved compiler name' ;; esac
                [ -f "$compiler" ] && [ ! -L "$compiler" ] && [ -x "$compiler" ] || fail 'system compiler must be a regular executable' ;;
            *) fail 'unsupported native build platform' ;;
        esac
        set -- "$@" --config build.platform "$platform" --output build.source "$scratch/program.c" \
            --execute build.compiler "$compiler" --execute-directory build.work "$scratch"
    fi
    input_key=compiler.input
    case "$mode" in
        lower|build-bytecode)
            input_key=native.input
            set -- "$@" --source "$stage_logical" "$stage_input" ;;
        bytecode|compile)
            set -- "$@" --source-directory project "$project" \
                --execute compiler.pipeline.capture "$root/bin/oox-capture" \
                --execute compiler.pipeline.body "$root/bin/oox-body" \
                --output compiler.pipeline.entry "$scratch/compiler-entry.txt" \
                --output compiler.pipeline.receipt "$scratch/compiler-capture.json" ;;
    esac
    if run_child /usr/bin/env -i "$root/bin/oox-native" \
        --config compiler.mode "$mode" --config "$input_key" "$stage_logical" --resource-profile compiler \
        --execute compiler.lowering.backend "$root/bin/oox-backend" \
        --execute-directory compiler.lowering.work "$scratch" \
        --output compiler.lowering.bytecode "$scratch/compiler-input.ooxbc" "$@" > "$stage_output"; then :; else
        status=$?; exit "$status"
    fi
    first=
    IFS= read -r first < "$stage_output" || :
    if [ "$first" = compiler-error ]; then cat "$stage_output" >&2; exit 1; fi
    if [ "$mode" = build-bytecode ]; then
        printf '%s\n' 'native compiler build complete' > "$scratch/expected-receipt"
        /usr/bin/cmp -s "$stage_output" "$scratch/expected-receipt" || fail 'invalid build acknowledgement; no fallback'
        [ -f "$scratch/program" ] && [ ! -L "$scratch/program" ] && [ -x "$scratch/program" ] || fail 'build did not produce an executable'
        return
    fi
    expected='#define _POSIX_C_SOURCE 200809L'
    [ "$mode" != bytecode ] || expected='oox-bytecode 1'
    [ "$first" = "$expected" ] || fail 'invalid compiler output envelope'
}
case "$command" in
    build|run|serve)
        native_stage bytecode "$logical" "$input" "$scratch/program.ooxbc" "$@"
        native_stage build-bytecode program.ooxbc "$scratch/program.ooxbc" "$scratch/build-receipt" "$@" ;;
    *) native_stage "$command" "$logical" "$input" "$scratch/source.c" "$@" ;;
esac
case "$command" in
    bytecode|compile|lower) cat "$scratch/source.c" ;;
    build)
        run_child /usr/bin/env -i "$root/bin/oox-native" \
            --config compiler.mode create-build-destination --resource-profile compiler \
            --directory-new build.destination "$output" > "$scratch/directory-receipt"
        run_child /usr/bin/env -i "$root/bin/oox-native" \
            --config compiler.mode publish-build-destination --resource-profile compiler \
            --source build.receipt "$scratch/directory-receipt" --directory-read build.destination "$output" \
            --asset build.executable "$scratch/program" --output-executable build.program "$output/program" > "$scratch/publication-receipt"
        printf '%s\n' 'native build publication complete' > "$scratch/expected-publication"
        /usr/bin/cmp -s "$scratch/publication-receipt" "$scratch/expected-publication" || fail 'invalid publication acknowledgement; no fallback' ;;
    run|serve)
        while [ "$application_offset" -gt 0 ]; do shift; application_offset=$((application_offset - 1)); done
        if [ "$command" = serve ]; then run_child /usr/bin/env -i "$scratch/program" --resource-profile service "$@"
        else run_child /usr/bin/env -i "$scratch/program" "$@"; fi ;;
esac

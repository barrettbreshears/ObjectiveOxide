#!/bin/sh
set -eu
PATH=/usr/bin:/bin
export PATH
umask 077
[ "$#" -eq 2 ] || { printf '%s\n' 'usage: build-native-staged-image-verifier.sh <trusted-staged-image> <new-tool-directory>' >&2; exit 64; }
image=$1 destination=$2
case "$image" in /*) ;; *) image="$PWD/$image" ;; esac
case "$destination" in /*) ;; *) destination="$PWD/$destination" ;; esac
[ ! -e "$destination" ] && [ ! -L "$destination" ] || { printf '%s\n' 'staged verifier destination already exists' >&2; exit 1; }
[ -f "$image/bin/oox" ] && [ ! -L "$image/bin/oox" ] && [ -x "$image/bin/oox" ] || { printf '%s\n' 'trusted staged compiler launcher is unavailable' >&2; exit 1; }
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
"$image/bin/oox" --project-root "$root" build "$root/runtime/staged-image-tool-driver.oox" "$destination"
[ -d "$destination" ] && [ ! -L "$destination" ] && [ -f "$destination/program" ] && [ ! -L "$destination/program" ] && [ -x "$destination/program" ] || exit 1
stage=$(/usr/bin/mktemp -d "$destination/.verifier.XXXXXXXX")
trap '/bin/rm -rf "$stage"' 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
/usr/bin/cc -std=c11 -O2 -Wall -Wextra -Werror "$root/scripts/native-image-tree-snapshot.c" -o "$stage/tree-snapshot"
/usr/bin/cc -std=c11 -O2 -Wall -Wextra -Werror "$root/scripts/native-signal-exec.c" -o "$stage/signal-exec"
/bin/cp "$root/scripts/native-staged-image-verifier.sh" "$stage/oox-staged-verify"
/bin/chmod 700 "$stage/tree-snapshot" "$stage/signal-exec" "$stage/oox-staged-verify"
/bin/ln "$stage/tree-snapshot" "$destination/tree-snapshot"
/bin/ln "$stage/signal-exec" "$destination/signal-exec"
/bin/ln "$stage/oox-staged-verify" "$destination/oox-staged-verify"
printf 'staged image verifier built: %s/oox-staged-verify\n' "$destination"

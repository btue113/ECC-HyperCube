#!/bin/sh
# Time the Linux kernel's BCH decoder (lib/bch.c) on one thread at the README's flip rates.
#
#   scripts/linux_bch/run.sh [kernel tag, default v6.12]
#   scripts/linux_bch/run.sh <kernel tag> <m> <t> <flip rate %>...   (one custom code instead)
#
# lib/bch.c is GPL-2.0 and is NOT part of this repository: it is downloaded into a temporary
# directory, compiled unmodified with the userspace shims in compat.h, and deleted afterwards.
# Only bench.c and compat.h (MIT OR Apache-2.0) live here.
set -eu
TAG=${1:-v6.12}
HERE=$(cd "$(dirname "$0")" && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/linux" "$TMP/asm"
# fetch <path in the kernel tree> <destination>: kernel.org first, then the GitHub mirror
fetch() {
  for url in "https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/plain/$1?h=$TAG" \
             "https://raw.githubusercontent.com/torvalds/linux/$TAG/$1"; do
    if curl -sSfL --retry 3 --retry-delay 2 -o "$2" "$url"; then return 0; fi
    echo "run.sh: could not download $url" >&2
  done
  echo "run.sh: giving up on $1 at $TAG" >&2
  exit 1
}
fetch lib/bch.c "$TMP/bch.c"
fetch include/linux/bch.h "$TMP/linux/bch.h"
cp "$HERE/compat.h" "$TMP/compat.h"
for h in types kernel init module slab bitops bitrev; do echo '#include "../compat.h"' > "$TMP/linux/$h.h"; done
# linux/errno.h is also a real system header on Linux (glibc's <errno.h> includes it), so the
# shim must hand over to it there, or EINVAL and friends go missing.
cat > "$TMP/linux/errno.h" <<'H'
#ifdef __linux__
#include_next <linux/errno.h>
#else
#include "../compat.h"
#endif
H
echo '#include "../compat.h"' > "$TMP/asm/byteorder.h"
case $(uname -m) in arm64|aarch64) CFLAGS="-O3 -mcpu=native" ;; *) CFLAGS="-O3 -march=native" ;; esac
cc $CFLAGS -w -I"$TMP" -c "$TMP/bch.c" -o "$TMP/bch.o"
cc $CFLAGS -I"$TMP" "$HERE/bench.c" "$TMP/bch.o" -o "$TMP/bench"
if [ $# -gt 1 ]; then
  shift
  "$TMP/bench" "$@"
  exit 0
fi
# m, t pairs bracketing EgCyclic's rate at n = 255, 1023, 4095; flip rates in percent.
"$TMP/bench" 8 10 0 1.0 1.25 1.5 1.75 2.0 2.25 2.5
"$TMP/bench" 8 11 1.0 1.25 1.5 1.75 2.0 2.25 2.5
"$TMP/bench" 10 24 0 1.0 1.25 1.5 1.75 2.0
"$TMP/bench" 10 25 1.0 1.25 1.5 1.75 2.0
"$TMP/bench" 12 61 0 0.9 1.0 1.125 1.25 1.375 1.5
"$TMP/bench" 12 62 0.9 1.0 1.125 1.25 1.375 1.5

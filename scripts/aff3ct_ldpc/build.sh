#!/bin/sh
# Build the 5G NR LDPC harness against an AFF3CT v3.0.2 static library (same build as
# scripts/aff3ct_realtime/build.sh):
#   AFF3CT=<aff3ct> scripts/aff3ct_ldpc/build.sh   (x86: replace -mcpu=native with -march=native)
set -e
: "${AFF3CT:?set AFF3CT to the AFF3CT source checkout}"
HERE=$(cd "$(dirname "$0")" && pwd)
c++ -std=gnu++11 -O3 -DNDEBUG -funroll-loops -mcpu=native \
  -DAFF3CT_COLORS -DAFF3CT_EXT_STRINGS -DAFF3CT_MULTI_PREC -DAFF3CT_POLAR_BIT_PACKING \
  -I"$AFF3CT/src" -I"$AFF3CT/include" -I"$AFF3CT/lib/cli/src" -I"$AFF3CT/lib/MIPP/src" \
  -I"$AFF3CT/lib/rang/include" -I"$AFF3CT/lib/date/include/date" \
  "$HERE/main.cpp" "$AFF3CT/build-lib/lib/libaff3ct-3.0.2.a" -o "$HERE/aff3ct_ldpc"
echo "built $HERE/aff3ct_ldpc"

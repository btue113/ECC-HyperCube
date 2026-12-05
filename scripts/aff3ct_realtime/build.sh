#!/bin/sh
# Build the polar real-time harness against an AFF3CT v3.0.2 checkout with a static library:
#   cd <aff3ct> && mkdir build-lib && cd build-lib
#   cmake .. -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="-funroll-loops -mcpu=native" \
#            -DAFF3CT_COMPILE_EXE=OFF -DAFF3CT_COMPILE_STATIC_LIB=ON && make -j
# then: AFF3CT=<aff3ct> scripts/aff3ct_realtime/build.sh   (x86: replace -mcpu=native with -march=native)
set -e
: "${AFF3CT:?set AFF3CT to the AFF3CT source checkout}"
HERE=$(cd "$(dirname "$0")" && pwd)
c++ -std=gnu++11 -O3 -DNDEBUG -funroll-loops -mcpu=native \
  -DAFF3CT_COLORS -DAFF3CT_EXT_STRINGS -DAFF3CT_MULTI_PREC -DAFF3CT_POLAR_BIT_PACKING \
  -I"$AFF3CT/src" -I"$AFF3CT/include" -I"$AFF3CT/lib/cli/src" -I"$AFF3CT/lib/MIPP/src" \
  -I"$AFF3CT/lib/rang/include" -I"$AFF3CT/lib/date/include/date" \
  "$HERE/main.cpp" "$AFF3CT/build-lib/lib/libaff3ct-3.0.2.a" -o "$HERE/aff3ct_realtime"
echo "built $HERE/aff3ct_realtime; run it from $AFF3CT (it reads conf/cde/awgn_polar_codes/5G)"

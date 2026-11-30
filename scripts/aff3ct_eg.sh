#!/bin/bash
# Standard-tool reference for the EgCyclic codes, using AFF3CT v3.0.2 (see docs/RESULTS.md, Reproduce):
#  - AFF3CT's own LDPC decoders (SPA belief propagation, MWBF bit flipping) on the same EG(2, 2^s)
#    parity-check matrices that EgCyclic uses (exported by scripts/eg_alist.py);
#  - AFF3CT's algebraic BCH decoder for the two bracketing equal-rate BCH codes (timing only; their
#    WER is the exact binomial tail).
# BSC via OOK + event-probability noise. WER runs on 8 threads; latency is the decode_siho average
# from a separate 1-thread run.
#
#   scripts/aff3ct_eg.sh /path/to/aff3ct > docs/wer/aff3ct_eg.csv      # ~30 min
set -eu
A=${1:?usage: aff3ct_eg.sh /path/to/aff3ct}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
D="$ROOT/target/alist"
python3 "$ROOT/scripts/eg_alist.py" "$D" >&2
TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT

run() { # n k p frames_cap threads aff3ct-args... -> "frames errors latency_us"
  local n=$1 k=$2 p=$3 cap=$4 th=$5; shift 5
  "$A" "$@" -N "$n" -K "$k" --chn-type BSC --mdm-type OOK -E EP -m "$p" -M "$p" -e 100 -n "$cap" \
    -t "$th" --ter-freq 0 --sim-stats 2>&1 | tr '\r' '\n' > "$TMP"
  local row fra fe lat
  row=$(grep -E '^ +-?[0-9]' "$TMP" | tail -1 | tr -s ' ')
  fra=$(echo "$row" | cut -d'|' -f3 | tr -d ' ')
  fe=$(echo "$row" | cut -d'|' -f5 | tr -d ' ')
  lat=$(grep -m1 'decode_siho ' "$TMP" | tr -s ' ' | awk -F'\\|\\|' '{print $4}' | awk -F'|' '{print $1}' | tr -d ' ')
  echo "$fra $fe $lat"
}
grid() {
  case $1 in
    255) echo "0.01 0.0125 0.015 0.0175 0.02 0.0225 0.025" ;;
    1023) echo "0.01 0.0125 0.015 0.0175 0.02" ;;
    4095) echo "0.009 0.01 0.01125 0.0125 0.01375 0.015" ;;
  esac
}
pct() { python3 -c "print(f'{$1 * 100:g}')"; }

echo "decoder,n,k,p_pct,frames,fe,fer,lat_us_1thread"
for cfg in "4 255 175 2000000 20000" "5 1023 781 200000 5000" "6 4095 3367 20000 1000"; do
  read -r s n k cap tcap <<< "$cfg"
  for dec in "SPA BP_FLOODING SPA" "MWBF BIT_FLIPPING MWBF"; do
    read -r name dt im <<< "$dec"
    for p in $(grid "$n"); do
      ldpc=(-C LDPC --dec-h-path "$D/eg_s$s.alist" --enc-type AZCW --src-type AZCW -D "$dt" --dec-implem "$im" -i 50)
      read -r fra fe _ <<< "$(run "$n" "$k" "$p" "$cap" 8 "${ldpc[@]}")"
      read -r _ _ lat <<< "$(run "$n" "$k" "$p" "$tcap" 1 "${ldpc[@]}")"
      echo "AFF3CT LDPC $name on EG,$n,$k,$(pct "$p"),$fra,$fe,$(python3 -c "print(f'{$fe / $fra:.3e}')"),$lat"
    done
  done
done
for cfg in "255 179 10" "255 171 11" "1023 788 24" "1023 778 25" "4095 3369 61" "4095 3357 62"; do
  read -r n k t <<< "$cfg"
  for p in $(grid "$n"); do
    read -r _ _ lat <<< "$(run "$n" "$k" "$p" 20000 1 -C BCH -T "$t")"
    echo "AFF3CT BCH t=$t,$n,$k,$(pct "$p"),,,,$lat"
  done
done

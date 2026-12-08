#!/bin/sh
# Evidence gate (run by verify.sh): rendering claims must be backed by a real frame of roms/mario.nes.
# Counts distinct colours in a screenshot taken after 300 frames with Start pressed at frame 90.
# evidence.min is a ratchet: raise it as the picture improves, never lower it.
[ -f roms/mario.nes ] || { echo "evidence: roms/mario.nes missing, skipped"; exit 0; }
min=$(cat evidence.min 2>/dev/null || echo 1)
out=$(mktemp)
cargo run -q -p nes-cli -- roms/mario.nes --frames 300 --press start@90 --screenshot "$out" >/dev/null 2>&1 || { echo "evidence: nes-cli run failed"; rm -f "$out"; exit 1; }
n=$(tail -c +16 "$out" | od -An -tx1 -w3 -v | sort -u | wc -l)
d="$(git rev-parse --git-dir)/openloop-evidence"; mkdir -p "$d"; cp "$out" "$d/frame.ppm"  # shown on the openloop dashboard
rm -f "$out"
echo "evidence: $n distinct colours in the mario frame (required >= $min)" | tee "$d/evidence.txt"
[ "$n" -ge "$min" ]

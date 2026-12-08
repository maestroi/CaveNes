#!/bin/sh
set -e
OUT=/tmp/mario.ppm
cargo run -p nes-cli -- roms/mario.nes --frames 300 --screenshot "$OUT"
python3 - "$OUT" <<'PY'
import sys
data = open(sys.argv[1],'rb').read()
# parse P6 header
parts = data.split(b'\n', 3)
# header: P6\n256 240\n255\n
idx = data.index(b'255\n') + 4
pix = data[idx:]
colors = set()
for i in range(0, len(pix), 3):
    colors.add(pix[i:i+3])
print(f"distinct colours: {len(colors)}")
PY

#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p ../qa
cc footage.c $(pkg-config --cflags --libs cairo) -O2 -o ../qa/footage
../qa/footage | ffmpeg -y -loglevel error -f rawvideo -pix_fmt bgr0 -s 1280x720 -r 30 -i - -vf scale=out_color_matrix=bt709 -c:v libx264 -crf 15 -pix_fmt yuv420p -color_primaries bt709 -colorspace bt709 -color_trc bt709 take.mp4
python3 sound.py

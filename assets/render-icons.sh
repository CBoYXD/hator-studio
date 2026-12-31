#!/bin/sh
set -eu
cd "$(dirname "$0")"
rsvg-convert -w 512 -h 512 hator-studio.svg -o hator-studio.png
rsvg-convert -w 640 -h 1080 mouse.svg -o mouse.png
magick hator-studio.png -define icon:auto-resize=256,128,64,48,32,24,16 -strip hator-studio.ico

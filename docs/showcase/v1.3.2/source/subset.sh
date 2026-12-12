#!/bin/sh
set -eu
cd "$(dirname "$0")"
for font in Sans-Regular Sans-Bold Serif-Regular;do
 f=/usr/share/fonts/opentype/noto/Noto${font%-*}CJK-${font#*-}.ttc
 pyftsubset "$f" --font-number=1 --text-file=ko.json --unicodes='U+0020-007E,U+00B7,U+2019,U+2013-2014,U+2192' --output-file="fonts/KR-$font.otf"
done

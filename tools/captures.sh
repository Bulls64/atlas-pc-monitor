#!/usr/bin/env bash
# Régénère les captures du README et du site à partir de l'inventaire d'exemple (tests/exemple.json) :
#   tools/captures.sh [en] [programme]      docs/captures/ (français, et site/img/) ou docs/captures/en/
# Outils : xvfb, openbox, xdotool, imagemagick, un pilote Vulkan ou OpenGL logiciel (mesa), Chrome pour la fiche A4.
# Les pages se choisissent à la souris : si la mise en page change, ajuster les coordonnées.
#
# Regenerates the screenshots of the README and the website from the sample inventory (tests/exemple.json), with the
# command and tools above. Pages are chosen with the mouse: if the layout changes, adjust the coordinates.
set -euo pipefail
cd "$(dirname "$0")/.."

lang=fr
if [ "${1:-}" = en ]; then lang=en; shift; fi
app=${1:-target/debug/AtlasPCMonitor}
out=docs/captures; [ $lang = fr ] || out=docs/captures/en
if [ $lang = fr ]; then share=900 theme=1014 constats=1282 fields=("Mme Dupont" "06 12 34 56 78" "Le PC est lent au démarrage et la batterie tient peu." "Contrôle SMART du disque ST1000LM035.")
else share=932 theme=1032 constats=1265 fields=("Mrs Smith" "+44 20 7946 0000" "The PC is slow to start and the battery does not last long." "SMART check of the ST1000LM035 disk."); fi

tmp=$(mktemp -d)
export DISPLAY=:78 HOME=$tmp TMPDIR=$tmp APPDATA=$tmp ATLAS_FAKE_SCAN=$PWD/tests/exemple.json ATLAS_FORCE_WINDOWS=1 LC_ALL=C.UTF-8
unset WAYLAND_DISPLAY
mkdir -p "$tmp/AtlasPC"
printf '{"last_version": "%s", "technician": "Chris"}' "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)" > "$tmp/AtlasPC/config.json"
Xvfb :78 -screen 0 1500x1500x24 >/dev/null 2>&1 & pids=$!
trap 'kill $pids 2>/dev/null' EXIT
sleep 2; openbox >/dev/null 2>&1 & pids="$! $pids"
sleep 1; "$app" --lang $lang >"$tmp/app.log" 2>&1 & pids="$! $pids"
sleep 8
win=$(xdotool search --name "^Atlas PC Monitor" | tail -1)
size() { xdotool windowsize --sync "$win" 1320 "$1" || true; sleep 1; }
click() { xdotool mousemove --window "$win" "$1" "$2" click 1; sleep .6; }
shot() { xdotool mousemove 2 2; sleep 1.2; import -window "$win" -strip "$out/$1.png"; echo "$out/$1.png $(identify -format %wx%h "$out/$1.png")"; }
page() { click 150 $((154 + 43 * $1)); }   # 0 vue d'ensemble, 1 constats, 4 mémoire, 5 carte mère, 7 stockage

size 1112; page 0; shot vue-ensemble
size $constats; page 1; shot constats
size 900; page 7; shot stockage
click $share 43; page 5; shot mode-partage; click $share 43
click $theme 43; size 1112; page 0; shot vue-ensemble-clair
size 1329; page 4; shot memoire-clair
click $theme 43; size 900; page 0; click 150 650; sleep 1.5

win=$(xdotool search --name "Fiche d'intervention|Intervention sheet" | tail -1)
y=(193 240 385 508)                       # l'introduction tient sur une ligne en anglais — the intro is one line in English
[ $lang = fr ] || y=(179 222 370 492)
for i in 0 1 2 3; do click 400 "${y[$i]}"; xdotool type --delay 40 "${fields[$i]}"; sleep .5; done
click 540 $([ $lang = fr ] && echo 577 || echo 566); click 300 100; shot fiche
click 540 719; sleep 2
sheet=$(ls "$tmp"/AtlasPCMonitor/fiche-*.html)
sed -i 's/<div class="toolbar">/<div class="toolbar" style="display:none">/' "$sheet"
google-chrome --headless=new --no-sandbox --disable-gpu --hide-scrollbars --screenshot="$tmp/a4.png" --window-size=900,1240 "file://$sheet" >/dev/null 2>&1
convert "$tmp/a4.png" -trim -bordercolor "$(convert "$tmp/a4.png" -format '%[pixel:p{2,2}]' info:)" -border 24 +repage -strip "$out/fiche-a4.png"

if [ $lang = fr ]; then
    for file in "$out"/*.png; do convert "$file" -quality 86 "site/img/$(basename "$file" .png).webp"; done
fi

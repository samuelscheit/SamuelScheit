#!/bin/zsh -l
# Open the portable copy and keep its aggregate file current in this terminal.
set -eu
cd "${0:A:h}"
destination="${STATS_OUTPUT:-$HOME/Downloads/Samuel-Scheit-HTML}"
if [[ ! -f "$destination/about/stats/index.html" ]]; then
    destination="$PWD/preview"
fi
if [[ ! -f "$destination/about/stats/index.html" ]]; then
    npm run preview
fi
if [[ "$#" == 0 ]]; then
    exec node activity/live.mjs --output "$destination" --open
fi
exec node activity/live.mjs --output "$destination" "$@"

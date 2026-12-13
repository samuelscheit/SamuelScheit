#!/bin/zsh -l
# The Finder launcher may be a symlink outside the checkout.
set -eu
cd "${0:A:h:h}"
destination="${STATS_OUTPUT:-$HOME/Downloads/Samuel-Scheit-HTML}"
if ! grep -q 'data-nv-ssr-hash' "$destination/about/stats/index.html" 2>/dev/null; then
    destination="$PWD/site/preview"
fi
if ! grep -q 'data-nv-ssr-hash' "$destination/about/stats/index.html" 2>/dev/null; then
    cargo run --locked -p scheit --release -- build --portable
fi
if [[ "$#" == 0 ]]; then
    set -- --open
fi
exec cargo run --locked -p scheit --release -- live --output "$destination" "$@"

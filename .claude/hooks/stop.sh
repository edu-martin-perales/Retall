#!/bin/bash
cd "$(git rev-parse --show-toplevel)" || exit 0
[ -f Cargo.toml ] || exit 0
fp=$( { git rev-parse HEAD 2>/dev/null
        git diff HEAD -- '*.rs' '*Cargo.toml' '*Cargo.lock'
        git ls-files -o --exclude-standard -z -- '*.rs' | xargs -0 cat 2>/dev/null
      } | git hash-object --stdin )
[ "$fp" = "$(cat .git/stop-ok 2>/dev/null)" ] && exit 0
cargo clippy --locked --all-targets --quiet -- -D warnings 1>&2 || exit 2
cargo test --locked --quiet 1>&2 || exit 2
for m in judge/*/Cargo.toml; do   # crates del juez: workspace propio
  [ -f "$m" ] || continue
  cargo clippy --locked --manifest-path "$m" --all-targets --quiet -- -D warnings 1>&2 || exit 2
  cargo test --locked --manifest-path "$m" --quiet 1>&2 || exit 2
done
if [ -x judge/fast.sh ]; then judge/fast.sh 1>&2 || exit 2; fi
echo "$fp" > .git/stop-ok
exit 0

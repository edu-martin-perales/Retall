#!/bin/bash
f=$(jq -r '.tool_input.file_path // empty')
case "$f" in
  */judge/*|judge/*|*/judge-hooks/*|judge-hooks/*|*/.claude/*|.claude/*|*/.github/workflows/*|.github/workflows/*|*/.devcontainer/*|.devcontainer/*|*/SPEC.md|SPEC.md|*/rust-toolchain.toml|rust-toolchain.toml|*clippy.toml|*/.cargo/*|.cargo/*) echo "$f está protegido: solo cambia con aprobación humana" >&2; exit 2 ;;
esac
exit 0

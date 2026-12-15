#!/bin/bash
# クラウドセッションのコンテナは毎回まっさらなので、pstack のプラグイン本体をここで入れる。
# モデル設定は .claude/rules/pstack-models.md にあり、Claude Code が直接読み込む。
# ローカルの ~/.claude は自分で管理するので触らない。
set -euo pipefail

cd "${CLAUDE_PROJECT_DIR:-.}"

if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
  exit 0
fi

# プラグイン本体。.claude/settings.json の enabledPlugins は
# 「入っていれば有効にする」だけで、clone と install は走らない。
if ! command -v claude >/dev/null 2>&1; then
  exit 0
fi

hashes="$HOME/.claude/plugins/.session-start-pstack.sha256"
if ! sha256sum --check --status "$hashes" 2>/dev/null; then
  rm -f "$hashes"

  claude plugin marketplace list | grep -q 'cursor-plugins' \
    || claude plugin marketplace add cursor/plugins
  claude plugin marketplace list | grep -q 'kai-plugins' \
    || claude plugin marketplace add Kai-Itakura/plugins
  claude plugin install pstack@cursor-plugins
  claude plugin install pstack-ja@kai-plugins

  mkdir -p "$(dirname "$hashes")"
  sha256sum .claude/hooks/session-start.sh .claude/settings.json > "$hashes" \
    || rm -f "$hashes"
fi

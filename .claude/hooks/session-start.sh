#!/bin/bash
# クラウドセッションのコンテナは毎回まっさらなので、pstack のモデル設定と
# プラグイン本体をここで戻す。ローカルの ~/.claude は自分で管理するので触らない。
set -euo pipefail

cd "${CLAUDE_PROJECT_DIR:-.}"

if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
  exit 0
fi

# 1. pstack のモデル設定。中身は /pstack:setup-pstack が決める。
#    置き場所が ~/.claude/rules/ なのは pstack の Claude Code アダプタの指定で、
#    CLAUDE.md や AGENTS.md に書くことは明示的に禁じられている。
rule_src=".claude/pstack-models.md"
rule_dst="$HOME/.claude/rules/pstack-models.md"
if [ -f "$rule_src" ]; then
  mkdir -p "$(dirname "$rule_dst")"
  cp "$rule_src" "$rule_dst"
fi

# 2. プラグイン本体。.claude/settings.json の enabledPlugins は
#    「入っていれば有効にする」だけで、clone と install は走らない。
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

#!/usr/bin/env bash
# topcoat-cli の版が、Cargo.lock の topcoat ライブラリの版と同じかを確かめる。
# バンドラはコンパイル済みバイナリを走査するので、版がずれるとアセットの扱いが食い違う。
set -euo pipefail

lib=$(awk '/^name = "topcoat"$/ { getline; gsub(/version = |"/, ""); print }' Cargo.lock)
cli=$(topcoat --version | awk '{ print $2 }')

if [ "$lib" != "$cli" ]; then
  echo "topcoat-cli は $cli、ライブラリは $lib で版が違う。cargo install topcoat-cli@$lib --locked で揃える" >&2
  exit 1
fi
echo "topcoat-cli とライブラリの版が同じ（$lib）"

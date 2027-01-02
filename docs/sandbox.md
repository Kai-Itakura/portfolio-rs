# サンドボックスで pi を動かす

pi にはツールごとの承認がないので、[Docker Sandboxes](https://docs.docker.com/sandboxes/) の microVM の中で動かす。Orca からは SSH でつなぐ。

- **pi** — Docker が公開している `docker.io/sbx/pi` をそのまま使う
- **Rust、topcoat-cli、just、C コンパイラ** — [`sandbox/topcoat-dev`](../sandbox/topcoat-dev) の mixin で足す。通信を許可するホストもここに書く

以下は、サンドボックスを立てるマシンで行う。Orca も同じマシンで動かす。

## 最初の 1 回

`sbx` は[公式の手順](https://docs.docker.com/sandboxes-cli/install/)で入れる。mixin のビルドに Docker（Buildx）も使う。

```sh
sbx login
sbx policy init balanced
sbx setup ssh
```

認証情報はホストに登録する。サンドボックスには仮の値だけが入り、通信するときにホストのプロキシが本物に置き換える。**サンドボックスの中で `/login` しない。** 本物のトークンが中に書き込まれる。

```sh
# Claude の Pro / Max を使う場合。`claude setup-token` で作ったトークンを入力する
sbx secret set-custom --host api.anthropic.com \
  --env ANTHROPIC_OAUTH_TOKEN --placeholder 'sk-ant-oat01-{rand}'

# API キーを使う場合は、上の代わりにこちら。両方は登録しない
sbx secret set anthropic

# このリポジトリだけを触れる fine-grained トークンを入力する
sbx secret set github
```

## 作る

リポジトリのルートで実行する。パスを渡さないので、ホストのフォルダは見えない。

```sh
sbx create --name portfolio docker.io/sbx/pi:1.12.0 \
  --kit ./sandbox/topcoat-dev \
  --kit docker.io/sbx/github-cli:2.108.0 \
  --kit docker.io/sbx/git-identity:1.0.0
```

`git-identity` は、ホストの git の `user.name` と `user.email` を中に渡す。

```sh
ssh portfolio.sbx
# ここからサンドボックスの中
git clone https://github.com/Kai-Itakura/portfolio-rs.git
cd portfolio-rs && just check
```

## Orca からつなぐ

1. **Settings → SSH → Add Target** で、Host に `portfolio.sbx`、Username に `_default_user_` を入れる。identity file は空にする
2. **Test** してから **Save** する
3. worktree を作るときに、**Run on** でこのサンドボックスを選ぶ

## 使い続ける

- 止めるのは `sbx stop portfolio`。中のファイルは残る
- **`sbx rm portfolio` は中のファイルも消す。** 先に push する
- 通信が拒否されたら `sbx policy allow network <ホスト>` で試し、続けて使うものは mixin の `runtime.allow` に足す
- mixin の変更は、作り直したサンドボックスにだけ効く
- `rust-toolchain.toml` の Rust や `Cargo.lock` の topcoat の版を上げたら、`topcoat-dev.yaml` の版も揃える

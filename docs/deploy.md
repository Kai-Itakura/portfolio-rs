# デプロイ（Cloud Run）

移行前の docs/architecture.md から、デプロイに関わる部分だけを残したもの。

| | 移行元 | 移行先 |
| --- | --- | --- |
| ホスティング | Cloudflare Workers（静的アセット） | Google Cloud Run（コンテナ） |

Cloud Run を選んだ理由: Topcoat は `#[tokio::main]` の常駐ランタイムを要求するため、
エッジ/サーバーレス関数では動かず、コンテナが必要。

サイトの URL（OG・canonical・サイトマップの絶対 URL）は `src/site.rs` の `BASE_URL`。Cloud Run に移したら差し替える。

学習対象外。オーナーが依頼したときだけ Claude が用意してよい。

要件:

- multi-stage build。ビルドステージで `cargo build --release` +
  `topcoat asset bundle --release`
- **ランタイムステージにはバイナリと `assets/` を同じディレクトリに置く。**
  `AssetBundle::load()` は実行ファイルの隣の `assets/` を読む
- **`ENV HOST=0.0.0.0`** が必須。既定は `127.0.0.1` なので、これが無いと
  Cloud Run からの接続を受けられない。`PORT` は Cloud Run が注入する（8080）
- `topcoat-cli` はアセットバンドルに必要。ビルドが重いので別ステージに分けてキャッシュする。
  **ライブラリと同じバージョンを入れること**（ずれると CLI が警告を出す）
- **ビルド時にネットワークが要る**（`build.rs` が Tailwind CLI を GitHub から、
  Lucide のアイコンセットを Iconify から取得する）。
  オフラインビルドが必要なら、Tailwind は `BuildConfig::executable_env("TAILWIND_CLI")`、
  アイコンは `iconify::BuildConfig::cache_dir(...)` でキャッシュをリポジトリに置く
- `topcoat::start` は SIGTERM でグレースフルシャットダウンする（Cloud Run と相性が良い）
- コスト対策: **`min-instances=0`（scale-to-zero）にすること。**
  これを 1 以上にすると常時課金になる

# 構成（決定事項）

移植を始める前に決めた最終構成。**実装前のスペックであり、実装そのものではない。**

## 全体像

| | 移行元 | 移行先 |
| --- | --- | --- |
| フレームワーク | Astro 5（完全静的出力） | Topcoat 0.10.0（サーバーレンダリング） |
| 言語 | TypeScript / Astro | Rust |
| スタイル | Tailwind CSS v4（Node 経由） | Tailwind CSS v4（Topcoat 経由・Node 不要） |
| 作品データ | Content Collections（Markdown） | 本文は Markdown、ほかのデータは JSONC（ADR 0003） |
| 画像 | `astro:assets`（webp + srcset 自動生成） | Topcoat の asset システム（最適化は自前） |
| フォント | Google Fonts（CDN） | Topcoat の `font-fontsource` で自己ホスト |
| ホスティング | Cloudflare Workers（静的アセット） | Google Cloud Run（コンテナ） |

Cloud Run を選んだ理由: Topcoat は `#[tokio::main]` の常駐ランタイムを要求するため、
エッジ/サーバーレス関数では動かず、コンテナが必要。

## ディレクトリ構成

```
portfolio-rs/
├── Cargo.toml
├── build.rs                  # Tailwind をビルド時に実行する
├── rust-toolchain.toml
├── justfile                  # fmt / clippy / test / lint をまとめて走らせる
├── Dockerfile                # （予定）Cloud Run 向け multi-stage
├── .dockerignore             # （予定）.gitignore を除外しないこと
├── .github/workflows/ci.yml  # fmt・clippy・test・lint/ の静的解析を走らせる
├── lint/                     # このリポジトリ独自の静的解析（cargo run -p lint）
├── docs/
├── app.css                   # Tailwind の入力（@theme のトークン）
├── src/
│   ├── main.rs               # topcoat::start(app::build_router())
│   ├── app.rs                # ルートレイアウト + トップページ + build_router()（共有の部品を app_context に登録する）
│   ├── app/                  # ページ。ページごとに依存を解決する。読み込みはクエリサービスを直接呼び、書き込みはワークフローを呼ぶ
│   │   ├── about.rs
│   │   ├── works.rs          # （予定）
│   │   └── works/
│   │       └── slug.rs       # （予定）
│   ├── site.rs               # サイト全体の定数（タイトル、説明文、言語など）
│   ├── components/           # 共通コンポーネント
│   ├── workflow/             # （予定）ワークフロー（書き込み）。コマンドを検証し、ドメインの関数を呼んで結果を返す。I/O はしない
│   ├── query_service/        # クエリサービス。DB から読んで表示用の型を作る（1 ファイル = 1 つの表示用の型）
│   ├── domain/               # 案件・技術などのドメインの型（docs/domain-model.md）
│   └── infrastructure/       # インメモリ DB と、v1 のデータの読み込み
├── assets/                   # 画像（favicon、ロゴなど）
├── content/                  # （予定）作品の本文（content/<作品 ID>.md）
└── data/
    └── v1.jsonc              # v1 の案件・技術・作品のデータ（ADR 0003）
```

## ルーティング

`module_router!()` によるモジュール構成ベースのルーティングを使う。
Astro のファイルベースルーティングとほぼ同じ考え方になる。

| URL | 移行先ファイル | 移行元 |
| --- | --- | --- |
| `/` | `src/app.rs` | `src/pages/index.astro` |
| `/about` | `src/app/about.rs` | `src/pages/about.astro` |
| `/works` | `src/app/works.rs` | `src/pages/works/index.astro` |
| `/works/{slug}` | `src/app/works/slug.rs` | `src/pages/works/[slug].astro` |

`/works/{slug}` の `slug` は作品の ID（`WorkId`）。旧サイトの `/works/sugutabe` のような名前の URL は引き継がない。

`src/app.rs` のレイアウトが全ページを包む（旧 `BaseLayout.astro` に相当）。

動的セグメントは、`works/slug.rs` の中で `module_param!(slug)` を宣言すると
`slug` モジュール自体が `{slug}` になる。URL に placeholder を書く必要はない。
`module_param!` は 0.10.0 で入った。明示パスのハンドラでは従来どおり `path_param!` を使う。

## 移植するコンポーネント

旧リポジトリの 18 コンポーネントを F3 デザインに対応づけたもの。
見た目の仕様は [`design.md`](design.md) を見ること。

新デザインにクライアントサイドの状態は無い。ハンバーガーメニューも含めてすべて CSS で組むので、
Topcoat の `$(...)` 式も Islands も使わない。

| 旧コンポーネント | 移行後 |
| --- | --- |
| `BaseLayout.astro` | `src/app.rs` の `#[layout]` |
| `Header.astro` / `Nav.astro` | 共通コンポーネントのナビ。860px 以下でドロワー。開閉は `<input type="checkbox">` + `:has()` |
| `Footer.astro` | 共通コンポーネントのフッター |
| `Hero.astro` | 各ルートのヒーロー。トップは `$ whoami` の 4 行 |
| `Container.astro` | 不要。左右余白はトークンで持つ |
| `Profile.astro` | `/about` のプロフィール 2 カラム |
| `Posts.astro` | 共通コンポーネントのカード |
| `Hobby.astro` / `HobbyList.astro` | カードを使い回す |
| `Skills.astro` / `Bar.astro` | `/about` の年表 + 使用件数 |
| `WorksHeader.astro` / `WorksBody.astro` / `WorksImage.astro` | `/works/{slug}` の本文 + メタ・モックアップ |
| `Pagination.astro` | `/works/{slug}` の前後ナビ |
| `Button.astro` | 共通コンポーネントのボタン（ソリッド / ゴースト） |
| `DefinitionList.astro` | `/works/{slug}` の `.metadl` |
| `SnsLinks.astro` | FontAwesome の SVG |

### 前後の作品ナビゲーションの仕様

`WorkId` の昇順（作品を作った順）に並べ、**`prev` が前の作品、`next` が次の作品**。
端では片方が空になり、そちらのリンクは表示しない。

Astro では `getStaticPaths` 内で計算していたが、Topcoat には静的生成が無いので
リクエスト時に解決する。

## 作品データ

旧構成は `src/content/works/*.md`（Content Collections）:

- ファイル名（id）がそのまま URL スラッグ
- `order` フィールドで表示順を制御
- Markdown 本文が作品詳細ページの about 欄になる
- フロントマター: `title` / `order` / `tools[]` / `time` / `url` / `lang` /
  `topImage` / `heroImage` / `mockUpImage` / `image1` / `image2`

**Topcoat には Markdown サポートが無い**ので、自分でパースする。

決定は [ADR 0003](adr/0003-v1-data-in-jsonc.md) のとおり。作品のデータは `data/v1.jsonc` に、
本文だけは `content/<作品 ID>.md` に置き、どちらも `include_str!` でコンパイル時に埋め込む。
画像は `ImageKey`（ファイル名）で指し、`asset!` の定数への対応はページ側に書く。

v1 は実行時のファイル I/O も DB も無い。管理画面（v2）を作る時点で、本文と画像を外部ストレージに、
作品のデータを DB に移す。Cloud Run のファイルシステムは揮発性なので、アップロードしたものは
コンテナの中には置けない。このサイトが書き込むデータは、案件の公開状態と作品（`Work`）の 2 つになる。

作品は個人開発の中に持ち、1 つの個人開発に 1 つまで持てる。作品は技術スタックを持たず、
持ち主の個人開発の技術スタックをすべてそのまま見せる。個人開発が公開されていなければ、作品も見せない。
別システムから案件が消えても、案件と作品は消さずに残し、二度と公開しない。
このサイトで消せるのは、別システムから消えた案件だけ。
型は [`domain-model.md`](domain-model.md) を見ること。

## 使用技術（Stack パネル）

トップと `/about` の「使用件数」のパネル。**件数はハードコードせず、案件ごとの使用技術から
コードで数える。** 最終的には、転職活動用に別で管理しているアプリ（プロジェクト・技術スタック・
STAR ログ）と連携して出す。v1 の案件データは、その置き換えを見越した形にしておく。

**案件と技術の正は別システム。** 実務の案件も個人開発も別システムから届く。
v1 は案件と技術を `data/v1.jsonc` に書いて起動時にインメモリ DB へ読み込み、読み取り専用の QueryService の裏に隠す。
連携後は、別システムのイベントをきっかけに同期し、案件と技術の写しを DB に置く（同期の具体的な仕組みは未定）。
件数とゲージは保存せず、表示のたびに写しから数える。

**数えるのは公開している案件だけ。** どの案件を公開するかはこのサイトが決め、公開していない案件は
年表にも使用件数にも出ない。作品は数えない。

読み取りは `Project` 集約を経由しない。QueryService が表示用のデータを返し、並び順もそこで決める。
`Project` の `tech_stack` は技術 ID の集合（`HashSet`）で、順序を持たない。
`Project` 集約は、別システムから届く項目と、このサイトが決める公開状態・作品を合わせ持つ。
型の設計は [`domain-model.md`](domain-model.md) を見ること。

### カテゴリ

別システムと同じ 5 カテゴリで持ち、5 つともパネルに出す。カテゴリは固定。

| カテゴリ | パネル | 今のデータで入るもの |
| --- | --- | --- |
| 言語 | 表示する | TypeScript, Go, Node.js, JavaScript, Rust, SQL |
| ライブラリ・フレームワーク | 表示する | React, Next.js, Tailwind CSS, React Router v7, Topcoat, NestJS, Prisma |
| DB | 表示する | MySQL, PostgreSQL |
| インフラ・開発ツール | 表示する | Docker, AWS, GitHub Actions, Kubernetes |
| 業務ツール | 表示する | （v1 は空。別システムの API から届く） |

分類で迷ったものの扱い: SQL / Node.js は言語、Tailwind CSS と Prisma は
ライブラリ・フレームワーク。別システムに出した指示ではカテゴリ名が「フレームワーク」なので、
連携するときに名前をそろえる。

### 数える対象（v1）

- **数えるもの**：上の 5 カテゴリに入るもの
- **数えないもの**：デザインツール、
  AI ツール、Git クライアントとホスティング、ホスティング・SaaS・EC 基盤、OS。
  加えて、個別に外したもの（Smarty / Python / PowerShell / PHP / Symfony / Twig / Fiber / HTML / CSS / Sass）。
  HTML / CSS / Sass はプログラミング言語ではないので、言語のカテゴリから外す（2026-12-07）
- **表記**：`React Router v7`、`GitHub Actions`。
  AWS のサービス名（CloudFront、Aurora など）は `AWS` にまとめる
- v1 のデータは、職務経歴書の技術欄を参考に仮置きしたもの。業務内容の本文にだけ出てくる技術は、個別に判断して足す（React）か外す（jQuery）。
  経歴書は参考資料にすぎず、年月などの判断基準にはしない

外したものや、本文から足し引きしたものを連携後にどう再現するかは、
システム連携ができた時点で決める。

### 案件（2026-09-30 時点・10 件）

この表の技術スタックは古く、見直す予定。個人開発も期間を持つことになったので、
「x 個人開発（期間なし）」の行と #0 の分け方も見直しの対象になる。カテゴリはいまの 5 つで正しい。

| # | 期間 | 案件 | 技術 |
| --- | --- | --- | --- |
| 0 | 22/06〜22/12 | デジハリ（卒業制作ほか） | JavaScript, HTML, Sass |
| 1 | 23/01〜23/06 | 自己学習・ポートフォリオ | TypeScript, Next.js, Sass, React |
| 2 | 23/07〜23/07 | エンタメ Web サイト運用 | TypeScript, Next.js, Sass, CSS, AWS, GitHub Actions |
| 3 | 23/08〜23/10 | 食品 toC EC 改修 | JavaScript, HTML, CSS |
| 4 | 23/11〜25/02 | デジタル教科書 新機能開発 | TypeScript, Node.js |
| 5 | 25/03〜25/09 | toB EC リプレイス | TypeScript, Node.js, Tailwind CSS, AWS, Docker, MySQL |
| 6 | 25/08〜25/09 | 自社サイトリプレイス | TypeScript, Sass, React, React Router v7, Docker |
| 7 | 26/01〜現在 | 工場生産管理システム | Go, TypeScript, React, React Router v7, PostgreSQL, Docker, Kubernetes, AWS, GitHub Actions |
| x | 期間なし | 個人開発 | TypeScript, Go, React, Next.js, NestJS, Docker, Prisma, AWS, SQL, PostgreSQL |
| 9 | 26/07〜現在 | このサイト | Rust, Topcoat, Tailwind CSS |

このサイトの Cloud Run は、デプロイした時点で足す。

### 並び順

カテゴリの中で、次の順に比べる。

1. 件数が多い順
2. 最後に使った時期（案件の終了月）が新しい順
3. 使い始めた時期（案件の開始月）が新しい順
4. 名前順

**個人開発の期間は 2 と 3 に使わない。** 個人開発は件数には数えるが、時期は実務の案件だけで決める。
個人開発でしか使っていない技術は、同じ件数の中で一番下に並ぶ。3 は「最近身に付けた技術ほど前に出す」ための基準で、
これが無いと 26/06 で並ぶ Go が名前順で後ろに回る。

### 表示

- パネルの中で 5 カテゴリを**縦に 1 列**に積み、各カテゴリの中は**2 列**で並べる。860px 以下ではカテゴリの中も 1 列
- **トップは各カテゴリ上位 4 件まで**、`/about` は全件。2 列で並べるので、トップは偶数件にして行を埋める。
  トップは見出しの右に「4 / 9」のように全体の何件中何件かを出し、`/about` に続きがあることを示す
- ゲージは 7 マスで全カテゴリ共通。カテゴリごとに最大値を変えると、DB の 1 件が満タンに見えるため
- マスの数は `件数 × 7 ÷ 全カテゴリで最も多い件数` を切り上げる。1 件でも必ず 1 マス以上点く

上の案件データでの結果は次のとおり（太字がトップに出るもの）。

| カテゴリ | 並び（件数） |
| --- | --- |
| 言語 | **TypeScript 7 → Go 2 → Node.js 2 → JavaScript 2** → Rust 1 → SQL 1 |
| ライブラリ・フレームワーク | **React 4 → Next.js 3 → Tailwind CSS 2 → React Router v7 2** → Topcoat 1 → NestJS 1 → Prisma 1 |
| DB | **PostgreSQL 2 → MySQL 1** |
| インフラ・開発ツール | **Docker 4 → AWS 4 → GitHub Actions 2 → Kubernetes 1** |
| 業務ツール | （v1 は空。API と連携してから出る） |

業務ツールは 2026-10-17 にパネルへ出すと決めた。データは別システムの API から届くので、
v1 では空のままでよい。行が 1 つもないカテゴリは、見出しごと隠す（データが届けば自然に出る）。

ゲージの最大値は、業務ツールが入っても**全カテゴリ共通のまま**にする。Slack のように多くの案件で
使ったツールが最大値になると、ほかのカテゴリのゲージは短くなるが、それは受け入れる。

## メタ情報（移行時に失ってはいけないもの）

旧 `BaseLayout.astro` / `src/lib/constants.ts` にあるもの:

- `<title>` — `pageTitle ? "{pageTitle} | Kai Itakura" : "Kai Itakura"`
- `description` / OG（`og:title` `og:description` `og:url` `og:site_name`
  `og:type=website` `og:locale=ja_JP` `og:image` + width/height）
- `twitter:card = summary_large_image`
- `canonical`
- 🔴 **`google-site-verification`** — Search Console の所有権確認。消すと確認が外れる
- `favicon` / `apple-touch-icon`
- サイトマップ（`<link rel="sitemap">`）。Topcoat の `sitemap` feature を使う
- Google Analytics（`PUBLIC_GA_ID` が設定されているときだけ出力する）

`site` URL（OG / canonical / sitemap の絶対 URL 用）は
現在 `https://portfolio.itakai199969-e42.workers.dev`。Cloud Run 移行後に差し替える。

## スタイリング

- トークン（色 9 / フォント 2 / 角丸 3 / ブレークポイント 2）は [`design.md`](design.md) にある。
  `@theme` の中身はあの表がそのまま入る
- ブレークポイントは **860px / 620px**。`@theme` で `--breakpoint-md` / `--breakpoint-sm` を
  上書きして、記述は `max-md:` / `max-sm:` のまま使う
- レスポンシブは **`@media` のみ**。`container-type` はどこにも付けない
- 旧 `src/styles/global.css` から引き継ぐのは `@layer base` のベーススタイルだけ。
  `@theme` のトークンは `design.md` のものに置き換える
- 引き継ぐベーススタイルに `scroll-behavior: smooth` が含まれる。
  `prefers-reduced-motion: reduce` で抑制すること

## デプロイ（Cloud Run）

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

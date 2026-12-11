# ドメインモデル

案件（Project）・技術（Technology）・作品（Work）のドメインを、関数型ドメインモデリングの形で書いたもの。
ドメインは**型**（データ）と**関数**（振る舞い）に分けて表す。型はふるまいを持たず、
ふるまいは型を受け取って型を返す関数として書く。

用語の定義は [`CONTEXT.md`](../CONTEXT.md)、データの流れは [`architecture.md`](architecture.md) を見ること。

## 記法

Scott Wlaschin『Domain Modeling Made Functional』の書き方に合わせる。

| 記法 | 意味 | Rust では |
| --- | --- | --- |
| `A AND B` | 両方を持つ（直積型） | `struct` |
| `A OR B` | どれか 1 つ（直和型） | `enum` |
| `A = Ulid` | 中身を包んだ単純型 | newtype（`struct A(Ulid)`） |
| `A -> B` | A を受け取り B を返す関数 | `fn(A) -> B` |
| `Result<A, E>` | 成功なら A、失敗なら E | `Result<A, E>` |

## データの持ち主

`Project` は、別システムから届く項目と、このサイトが決める項目を合わせ持つ集約。

| 項目 | 持ち主 | このサイトでは |
| --- | --- | --- |
| `id` / `title` / `description` / 種類 / `period` / `techStack` | 別システム | 読むだけ（写し） |
| 公開状態（`publication`） | **このサイト** | 書く・読む |
| 作品（`work`） | **このサイト** | 書く・読む |
| 技術 | 別システム | 読むだけ（写し） |

- 案件と技術は、実務も個人開発も別システムから届く
- 同期は別システムのイベントをきっかけにする。具体的な仕組みは未定
- 同期のときに案件と技術の写しを保存し、表示は写しから組み立てる
- 同期は、別システムから届く項目だけを書き換える。公開状態と作品には触れない
- **同期は案件を消さない。** 別システムから消えた案件は、作品ごと残して「別システムから消えた」印を付ける。
  作品はこのサイトで作った多くのデータを持つので、消すと取り戻せないため
- このサイトで案件を消せるのは、別システムから消えた案件だけ。消すと作品も一緒に消える
- 同期で新しく届いた案件は、非公開（`Unpublished`）から始まる。見せるかどうかは、このサイトで決めてから公開する
- 別システムから消えた案件が、また届くことは無い（前提）。届いた場合の扱いは決めていない
- v1 は同期が無く、データを `data/v1.jsonc` に書いて起動時にインメモリ DB へ読み込む（[ADR 0003](adr/0003-v1-data-in-jsonc.md)）
- **別システムとの契約は、このサイトのドメインに合わせる（いまの計画）。** 同期のコードが届いたデータをドメインの型へ翻訳し、
  ドメインは契約に依存しない。カテゴリ名の違いは翻訳で対応させ、5 つにないカテゴリは契約違反としてエラーにする
  （[ADR 0002](adr/0002-other-system-contract.md)）

## 型

### 単純型

```
data ProjectId    = Ulid
data TechnologyId = Ulid
data WorkId       = Ulid
data ImageKey     = String
```

3 つの ID は中身がどれも ULID だが、別の型なので取り違えられない。
`ProjectId` と `TechnologyId` は別システムが発行する。`WorkId` だけは、このサイトが作品を作るときに発行する。
`ImageKey` は作品の画像を指すキーで、中身は文字列（下の「作品」を参照）。

### 期間

```
data YearMonth =
    year: Int
    AND month: Month

data Month =
    January OR February OR March OR April OR May OR June
    OR July OR August OR September OR October OR November OR December

data Period =
    Past
        start: YearMonth
        AND end: YearMonth
    OR Ongoing
        start: YearMonth
```

- 期間は月単位で、日は持たない
- 終了月の無い `Past` と、終了月のある `Ongoing` は書けない
- 実務の案件も個人開発も期間を持つ。どちらも開始月は必ずあり、終了月は無いこともある
- 開始月と終了月が同じ（1 ヶ月だけの案件）でもよい

### 案件の種類と作品

```
kind ProjectKind =
    Professional
    OR Personal

data Professional =
    （データなし）

data Personal =
    work: Option<Work>

data Work =
    id: WorkId
    AND title: String
    AND description: String
    AND liveSite: Option<String>
    AND body: String
    AND cardImage: ImageKey
    AND mockUp: ImageKey
```

- `ProjectKind` は、案件の種類を表す**型の集まり**。`Professional` と `Personal` の 2 つの型だけが属し、ほかの型は足せない
  （コードでは封じたトレイト。下の「案件」を参照）
- 期間の形は種類によらず同じなので、**期間から種類を推測しない**。種類は別システムのデータが明示する
- 作品は個人開発の中に持つ。実務の案件は作品を持てず、1 つの個人開発に作品は 1 つまで。どちらも型で守る
- 作品は技術スタックを持たない。持ち主の個人開発の技術スタックをすべてそのまま見せる
- 期間と言語も持たない。どちらも持ち主の個人開発から導く（期間は `period`、言語は技術スタックのうち言語のカテゴリのもの）
- タイトルと説明は、個人開発とは別に作品自身が持つ
- `liveSite` は稼働中のサイトへのリンク。手元でしか動かない作品は持たない
- `body` は作品詳細の本文で、Markdown
- 画像はカード画像とモックアップの 2 枚。カード画像は `/` と `/works` のカードに、モックアップは作品詳細に出す
- **ドメインは画像の置き場を知らず、`ImageKey` だけを持つ。** キーを画像に引き当てるのはページ側で、
  v1 は `asset!` の定数（ADR 0001）、管理画面を作ったあとはストレージの URL に引き当てる。
  ドメインに Topcoat の `Asset` 型を持ち込まないため
- **`WorkId` をスラッグと並び順に使う。** URL は `/works/{WorkId}`、並びは `WorkId` の昇順。
  ULID の前半は発行した時刻なので、並びは「このサイトで作品を作った順」になり、個人開発の期間の順ではない
- 作品は個人開発の中に持つ子のエンティティなので、`WorkId` は案件の中で作品を見分けられればよい。
  ただ、スラッグに使うのでサイト全体で一意になる ULID にする

### 公開状態

```
data Publication =
    Published
    OR Unpublished
    OR RemovedUpstream
```

- 公開している案件だけが、年表・使用件数・作品として見える
- `RemovedUpstream` は、別システムから消えた案件。最初から無かったものとして扱い、二度と公開しない
- 「消えたのに公開している」状態は、2 つの真偽値ではなく 1 つの直和型にすることで書けなくしている

### 案件

```
data Project<K: ProjectKind> =
    id: ProjectId
    AND title: String
    AND description: String
    AND period: Period
    AND techStack: Set<TechnologyId>
    AND publication: Publication
    AND kind: K

data AnyProject =
    Professional of Project<Professional>
    OR Personal of Project<Personal>
```

- `Project` は種類 `K` を型の引数に持つ。`Project<Professional>` と `Project<Personal>` は別の型になり、
  個人開発だけの関数は `Project<Personal>` だけが受け取る
- `K` に使えるのは `ProjectKind` に属する 2 つの型だけ。コードでは `K: ProjectKind` という制約（トレイト境界）で守り、
  `ProjectKind` は封じたトレイト（sealed trait）にして、ほかの型が実装できないようにする
- `AnyProject` は、種類がまだ分からない案件。保存先から読んだ案件や、種類の混ざった一覧（年表など）に使う。
  種類ごとの関数を呼ぶ前に、`AnyProject` を 1 度だけ振り分ける
- `techStack` は技術そのものではなく、ID の集合で参照する。同じ技術は 2 回入らず、順序は持たない

### 技術とカテゴリ

```
data Category =
    Language
    OR Framework
    OR Database
    OR Infrastructure
    OR BusinessTool

data Technology =
    id: TechnologyId
    AND name: String
    AND category: Category
```

| `Category` | 表示名 |
| --- | --- |
| `Language` | 言語 |
| `Framework` | ライブラリ・フレームワーク |
| `Database` | DB |
| `Infrastructure` | インフラ・開発ツール |
| `BusinessTool` | 業務ツール |

技術は必ずどれか 1 つのカテゴリに属する。カテゴリは技術の側が持ち、案件は持たない。

### エラー

```
data PeriodError =
    EndBeforeStart

data PublishError =
    RemovedUpstream

data DeleteError =
    NotRemovedUpstream

data AddWorkError =
    RemovedUpstream
    OR AlreadyHasWork
```

## 型どうしの関係

```
AnyProject ──┬── Project<Professional>
             └── Project<Personal>

Project<K> ──┬── ProjectId
             ├── Period ── YearMonth
             ├── Publication
             ├── K（Professional か Personal）── Work（Personal のみ、1 つまで）
             └── Set<TechnologyId> ┄┄┄> Technology ──┬── TechnologyId
                                                     └── Category
```

- 実線（`──`）は値として中に持つ
- 点線（`┄┄┄>`）は ID で参照する。`Project` と `Technology` は別の集約で、片方を変えても、もう片方の中身は変わらない
- 案件と技術は多対多。1 つの案件は複数の技術を使い、1 つの技術は複数の案件で使われる

## 関数

### 生成（スマートコンストラクタ）

外から届いた形を、ドメインの型に変換する。失敗しうるものは `Result` を返す。

```
periodFromDates    : YearMonth -> Option<YearMonth> -> Result<Period, PeriodError>
projectIdFrom      : Ulid -> ProjectId
technologyIdFrom   : Ulid -> TechnologyId
```

- `periodFromDates` は、終了月が無ければ `Ongoing`、あれば `Past` を返す。
  終了月が開始月より前なら `EndBeforeStart` で失敗する
- 種類は別システムのデータをそのまま使うので、期間から種類を導く関数は持たない
- コードでは `Period::from_dates`、`From<Ulid> for ProjectId`、`From<Ulid> for TechnologyId`

### 案件の状態を変える（このサイトが持つ項目だけ）

```
publish            : Project<K> -> Result<Project<K>, PublishError>
unpublish          : Project<K> -> Project<K>
markRemovedUpstream: Project<K> -> Project<K>
ensureDeletable    : Project<K> -> Result<(), DeleteError>
addWork            : Work -> Project<Personal> -> Result<Project<Personal>, AddWorkError>
```

- 公開状態の関数は、どの種類 `K` にも 1 度だけ書く（コードでは `impl<K: ProjectKind> Project<K>`）
- `addWork` は `Project<Personal>` だけが受け取る（コードでは `impl Project<Personal>`）。
  実務の案件に作品を足す呼び出しは、型の上で書けない

- `publish` は、別システムから消えた案件なら `RemovedUpstream` で失敗する
- `unpublish` は、公開している案件を非公開にする。消えた案件はそのまま
- `markRemovedUpstream` は、同期が別システムから消えた案件に使う。公開状態は `RemovedUpstream` になる
- `addWork` は、別システムから消えた案件なら `RemovedUpstream`、
  すでに作品があれば `AlreadyHasWork` で失敗する（この順に検査する）。
  公開していない個人開発にも足せる。作品は、個人開発を公開するまで見えない
- `ensureDeletable` は、別システムから消えた案件でなければ `NotRemovedUpstream` で失敗する。
  実際に消すのは保存を担う側で、消す前に必ずこれを通す
- どれも純粋な関数。コードでは `self` を受け取り、新しい `Project` を返すメソッドにする（`&mut self` で書き換えない）。
  失敗すると渡した値は返らないが、失敗したものは保存し直さないので困らない。
  `ensureDeletable` は何も変えないので `&self` を受け取る

### 表示のための計算（クエリサービス）

ドメインの外の `src/query_service/` に置く。DB（v1 はインメモリ DB）から読み、表示用の型を返す。
状態は変えず、結果は保存しない。DB を受け取り、表示用の型をそのまま返す。
ページから直接呼ぶ。ワークフローは通さない（ワークフローは書き込みだけを扱う）。
1 つのページで複数のクエリサービスを使うときも、組み合わせはページでやる。

```
getStackPanel : InMemoryDb -> StackPanel
getTimeline   : InMemoryDb -> Timeline
```

- どちらも公開している案件だけを対象にする。作品も、持ち主の個人開発が公開しているときだけ見せる
- `getStackPanel` は案件だけを数え、作品は数えない。どの公開している案件にも使われていない技術は行にしない。
  カテゴリは 5 つとも、決まった順（言語、ライブラリ・フレームワーク、DB、インフラ・開発ツール、業務ツール）で返す
- `getTimeline` は開始月が新しい順に並べる。開始月が同じなら、継続中を先に、次に終了月が新しい順
- 件数とゲージは、保存した写しから表示のたびに計算する。保存すると元のデータと食い違う余地が生まれ、
  ゲージは最大値が変わるたびに全行が変わるため
- ゲージは 7 マス。全カテゴリで最も多い件数を 7 マスとし、`件数 × 7 ÷ 最大件数` を切り上げる（1 件でも 1 マス以上点く）
- `getTimeline` は、期間を表示用の文字列にして返す。終わった案件は `2023.01 - 2023.06（6ヶ月）`、継続中は `2026.07 - 現在`。
  長さは開始月と終了月を両方含めて数え、12 ヶ月以上は「1年4ヶ月」、割り切れるときは「1年」と書く。
  ページはドメインの `YearMonth` を使えないため、日付の整形もクエリサービスでする
- カテゴリの表示名（「言語」など）は `getStackPanel` が付ける。ページはドメインの `Category` を使えないため

表示用の型（`StackPanel`、`StackPanelCategory`、`StackPanelRow`、`Timeline`、`TimelineItem`）は、
それぞれのクエリサービスのファイルに置く。
件数・ゲージ・並び順の規則は [`architecture.md`](architecture.md) の「使用技術（Stack パネル）」にある。

## 不変条件のありか

| 規則 | 守り方 |
| --- | --- |
| 継続中の期間は終了月を持たない | 型（`Ongoing` に `end` が無い） |
| 1 つの案件に同じ技術は 2 回入らない | 型（`Set`） |
| 案件 ID と技術 ID を取り違えない | 型（別の単純型） |
| 案件の種類を期間から取り違えない | 型（種類を型の引数 `K` で明示して持つ） |
| 案件の種類は実務の案件と個人開発の 2 つだけ | 型（封じたトレイト `ProjectKind`） |
| 実務の案件は作品を持たない | 型（`Professional` にデータが無く、`addWork` は `Project<Personal>` だけが受け取る） |
| 1 つの個人開発に作品は 1 つまで | 型（`Option<Work>`） |
| 別システムから消えた案件は公開しない | 型（`Publication` の 1 つの状態）と関数（`publish`） |
| 月は 1 月〜12 月のどれか | 型（`Month` は 12 個の値だけを持つ。コードでは `chrono::Month`） |
| 終了月は開始月より前にならない | 関数（`periodFromDates`）。`Period::Past { .. }` と直接書くと検査を通らない |
| 消せるのは別システムから消えた案件だけ | 関数（`ensureDeletable`）。保存を担う側が消す前に呼ぶ |
| 別システムから消えた案件には作品を足せない | 関数（`addWork`） |
| 技術の名前が重複しない | 未決。1 つの `Technology` では検査できない、一覧全体の規則 |

## 未決

- 同期の仕組み。別システムのイベントをきっかけにすることは決定。具体的な仕組みは未定
- 案件の技術スタックのデータ。v1 にコードで書く案件ごとの技術スタックは古いので見直す

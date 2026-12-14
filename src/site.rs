pub const TITLE: &str = "Kai Itakura";

/// 既定の説明文。ページが `description` を渡さなかったときに使う。
pub const DESC: &str = "東京でWebエンジニアをしています。好きな言語はGoとTypeScriptです。";

/// `<html lang>` に入れる言語コード。
pub const LANG: &str = "ja";

/// `og:locale`。`LANG` とは形式が違うので別に持つ。
pub const LOCALE: &str = "ja_JP";

/// `og:type`。
pub const OG_TYPE: &str = "website";

/// サイトを公開している URL。OG・canonical・サイトマップの絶対 URL に使う。
/// Cloud Run に移したら差し替える。
pub const BASE_URL: &str = "https://portfolio.itakai199969-e42.workers.dev";

/// Search Console の所有権確認のコード。消すと確認が外れる。
pub const GOOGLE_SITE_VERIFICATION: &str = "NNNsuX41_1FbiLGiscTOFlclVFO3CYMPXODEQW-BQ_E";

/// Google Analytics の測定 ID を読む環境変数。設定されていなければ GA のタグを出さない。
pub const GA_ID_ENV: &str = "PUBLIC_GA_ID";

pub const GITHUB_URL: &str = "https://github.com/Kai-Itakura";

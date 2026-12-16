use topcoat::{
    Result,
    asset::{Asset, AssetConfig, asset},
    context::{Cx, app_context, base_url},
    font::fontsource::fontsource_font,
    router::request::uri,
    tailwind,
    view::{Child, Unescaped, View, component, view},
};

use crate::{
    components::{footer::footer, header::header},
    site,
};

const FAVICON: Asset = asset!("assets/favicon.png");
const APPLE_TOUCH_ICON: Asset = asset!("assets/apple-touch-icon.png");
const OG_IMAGE: Asset = asset!("assets/portfolio.png");
const OG_IMAGE_WIDTH: &str = "2880";
const OG_IMAGE_HEIGHT: &str = "1580";

#[component]
pub async fn base_layout(
    cx: &Cx,
    #[default]
    #[into]
    title: Option<&str>,
    #[default(site::DESC)] description: &str,
    child: Child<'_>,
) -> Result<impl View> {
    let title = match title {
        Some(page_title) => format!("{page_title} | {}", site::TITLE),
        None => site::TITLE.to_owned(),
    };
    let url = base_url(cx).join(uri(cx).path());
    let og_image_url = base_url(cx).join(&app_context::<AssetConfig>(cx).resolve(OG_IMAGE));
    let ga_id = std::env::var(site::GA_ID_ENV)
        .ok()
        .filter(|id| is_ga_id(id));

    Ok(view! {
        <!DOCTYPE html>
        <html class="bg-bg" lang=(site::LANG)>
            <head>
                <title>(title.as_str())</title>
                head_meta(
                    title: title.as_str(),
                    description: description,
                    url: url.as_str(),
                    og_image_url: og_image_url.as_str(),
                    ga_id: ga_id.as_deref()
                )
                <link rel="icon" href=(FAVICON) />
                <link rel="apple-touch-icon" href=(APPLE_TOUCH_ICON) />
                topcoat::font::link(font: fontsource_font!(GEIST))
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                topcoat::dev::script()
            </head>
            <body
                class="bg-bg font-sans text-sm/[1.6] tracking-[-0.006em] text-fg \
                       max-sm:text-[13.5px]/[1.6]"
            >
                header()
                (child)
                footer()
            </body>
        </html>
    })
}

/// 旧サイトから引き継いだ `<head>` のメタ情報。消すと検索結果やシェアの表示、
/// Search Console の所有権確認が壊れるので、テストで出ていることを確かめる。
#[component]
async fn head_meta(
    title: &str,
    description: &str,
    url: &str,
    og_image_url: &str,
    ga_id: Option<&str>,
) -> Result<impl View> {
    let ga_script = ga_id.map(|id| {
        (
            format!("https://www.googletagmanager.com/gtag/js?id={id}"),
            // `id` は `is_ga_id` で英数字とハイフンだけだと確かめてある
            Unescaped::new_unchecked(format!(
                "window.dataLayer = window.dataLayer || [];\
                 function gtag(){{dataLayer.push(arguments);}}\
                 gtag('js', new Date());\
                 gtag('config', '{id}');"
            )),
        )
    });
    Ok(view! {
        <meta name="description" content=(description) />
        <link rel="canonical" href=(url) />
        <meta property="og:title" content=(title) />
        <meta property="og:description" content=(description) />
        <meta property="og:url" content=(url) />
        <meta property="og:site_name" content=(site::TITLE) />
        <meta property="og:type" content=(site::OG_TYPE) />
        <meta property="og:locale" content=(site::LOCALE) />
        <meta property="og:image" content=(og_image_url) />
        <meta property="og:image:width" content=(OG_IMAGE_WIDTH) />
        <meta property="og:image:height" content=(OG_IMAGE_HEIGHT) />
        <meta name="twitter:card" content="summary_large_image" />
        <meta
            name="google-site-verification"
            content=(site::GOOGLE_SITE_VERIFICATION)
        />
        <link rel="sitemap" href="/sitemap.xml" />
        if let Some((src, script)) = ga_script {
            <script async=(true) src=(src)></script>
            <script>(script)</script>
        }
    })
}

/// Google Analytics の測定 ID として受け付ける形か。`<script>` に埋め込むので、英数字とハイフンだけを通す
fn is_ga_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use topcoat::view::ViewExt;

    use super::*;

    async fn render_head_meta(ga_id: Option<&str>) -> String {
        let cx = Cx::default();
        let __cx = &cx;
        view! {
            head_meta(
                title: "Kai Itakura",
                description: "説明",
                url: "https://example.com/about",
                og_image_url: "https://example.com/og.png",
                ga_id: ga_id
            )
        }
        .single()
        .await
        .unwrap()
        .render(__cx)
    }

    #[tokio::test]
    async fn head_meta_renders_every_inherited_tag_when_ga_id_is_none() {
        let ga_id = None;

        let result = render_head_meta(ga_id).await;

        for expected in [
            r#"<meta name="description" content="説明"/>"#,
            r#"<link rel="canonical" href="https://example.com/about"/>"#,
            r#"<meta property="og:title" content="Kai Itakura"/>"#,
            r#"<meta property="og:description" content="説明"/>"#,
            r#"<meta property="og:url" content="https://example.com/about"/>"#,
            r#"<meta property="og:site_name" content="Kai Itakura"/>"#,
            r#"<meta property="og:type" content="website"/>"#,
            r#"<meta property="og:locale" content="ja_JP"/>"#,
            r#"<meta property="og:image" content="https://example.com/og.png"/>"#,
            r#"<meta property="og:image:width" content="2880"/>"#,
            r#"<meta property="og:image:height" content="1580"/>"#,
            r#"<meta name="twitter:card" content="summary_large_image"/>"#,
            r#"<meta name="google-site-verification" content="NNNsuX41_1FbiLGiscTOFlclVFO3CYMPXODEQW-BQ_E"/>"#,
            r#"<link rel="sitemap" href="/sitemap.xml"/>"#,
        ] {
            assert!(result.contains(expected), "missing {expected} in {result}");
        }
        assert!(!result.contains("googletagmanager"));
    }

    #[tokio::test]
    async fn head_meta_renders_ga_scripts_when_ga_id_is_some() {
        let ga_id = Some("G-ABC123");

        let result = render_head_meta(ga_id).await;

        assert!(result.contains("https://www.googletagmanager.com/gtag/js?id=G-ABC123"));
        assert!(result.contains("gtag('config', 'G-ABC123');"));
    }

    #[test]
    fn is_ga_id_returns_true_when_id_has_letters_digits_and_hyphens() {
        let id = "G-ABC123";

        let result = is_ga_id(id);

        assert!(result);
    }

    #[test]
    fn is_ga_id_returns_false_when_id_has_a_quote() {
        let id = "G-1'</script>";

        let result = is_ga_id(id);

        assert!(!result);
    }

    #[test]
    fn is_ga_id_returns_false_when_id_is_empty() {
        let id = "";

        let result = is_ga_id(id);

        assert!(!result);
    }
}

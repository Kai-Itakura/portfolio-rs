use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct QueryServiceOnlyFromPage;

impl Rule for QueryServiceOnlyFromPage {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if cx.in_page || cx.in_query_service {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "query_service") {
            cx.report_violation(
                item.use_token.span,
                "query-service-only-from-page",
                "クエリサービスを `use` できるのは、ページだけ。ワークフロー（書き込み）は読み込み側を使わない"
                    .to_string(),
            );
        }
    }
}

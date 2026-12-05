use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct QueryServiceOnlyFromApplication;

impl Rule for QueryServiceOnlyFromApplication {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if cx.in_workflow || cx.in_page || cx.in_query_service {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "query_service") {
            cx.report_violation(
                item.use_token.span,
                "query-service-only-from-application",
                "クエリサービスを `use` できるのは、ページ（依存を解決する場所）とワークフローだけ"
                    .to_string(),
            );
        }
    }
}

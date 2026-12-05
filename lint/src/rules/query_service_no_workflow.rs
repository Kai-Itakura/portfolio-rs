use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct QueryServiceNoWorkflow;

impl Rule for QueryServiceNoWorkflow {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if !cx.in_query_service {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "workflow") {
            cx.report_violation(
                item.use_token.span,
                "query-service-no-workflow",
                "クエリサービスがワークフローを `use` している。クエリサービスは読み込み専用で、ワークフローに依存しない"
                    .to_string(),
            );
        }
    }
}

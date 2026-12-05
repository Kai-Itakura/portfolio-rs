use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct InfrastructureOnlyFromAllowed;

impl Rule for InfrastructureOnlyFromAllowed {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if cx.in_page || cx.in_query_service || cx.in_infrastructure {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "infrastructure") {
            cx.report_violation(
                item.use_token.span,
                "infrastructure-only-from-allowed",
                "インフラを `use` できるのは、ページ（依存を解決する場所）・クエリサービス・インフラ自身だけ"
                    .to_string(),
            );
        }
    }
}

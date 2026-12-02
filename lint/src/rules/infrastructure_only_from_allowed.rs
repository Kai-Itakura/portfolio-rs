use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct InfrastructureOnlyFromAllowed;

impl Rule for InfrastructureOnlyFromAllowed {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if cx.in_dependency || cx.in_query_service || cx.in_infrastructure {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "infrastructure") {
            cx.report(
                item.use_token.span,
                "infrastructure-only-from-allowed",
                "インフラを `use` できるのは、組み立てる場所（dependency.rs）・クエリサービス・インフラ自身だけ"
                    .to_string(),
            );
        }
    }
}

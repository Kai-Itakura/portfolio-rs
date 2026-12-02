use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

const LOWER_LAYERS: &[&str] = &["domain", "infrastructure", "query_service"];

pub struct PresentationOnlyApplication;

impl Rule for PresentationOnlyApplication {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if !cx.in_presentation {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        for layer in LOWER_LAYERS {
            if refers_to_crate_module(&item.tree, layer) {
                cx.report(
                    item.use_token.span,
                    "presentation-only-application",
                    format!(
                        "ページやコンポーネントが `{layer}` を `use` している。データは組み立てる場所（dependency.rs）とアプリケーション層から受け取る"
                    ),
                );
            }
        }
    }
}

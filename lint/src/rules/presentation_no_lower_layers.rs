use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

const ALL_LOWER_LAYERS: &[&str] = &["domain", "infrastructure", "query_service"];
const PAGE_FORBIDDEN: &[&str] = &["domain"];

pub struct PresentationNoLowerLayers;

impl Rule for PresentationNoLowerLayers {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if !cx.in_presentation {
            return;
        }
        let forbidden = if cx.in_page {
            PAGE_FORBIDDEN
        } else {
            ALL_LOWER_LAYERS
        };
        let Item::Use(item) = item else {
            return;
        };
        for layer in forbidden {
            if refers_to_crate_module(&item.tree, layer) {
                cx.report_violation(
                    item.use_token.span,
                    "presentation-no-lower-layers",
                    format!(
                        "`{layer}` を `use` している。ページはドメインを直接使わず、コンポーネントはページから値を受け取る"
                    ),
                );
            }
        }
    }
}

use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct ApplicationNoInfrastructure;

impl Rule for ApplicationNoInfrastructure {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if !cx.in_application {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "infrastructure") {
            cx.report(
                item.use_token.span,
                "application-no-infrastructure",
                "アプリケーション層がインフラを `use` している。必要なものは、組み立てる場所（dependency.rs）から関数で受け取る"
                    .to_string(),
            );
        }
    }
}

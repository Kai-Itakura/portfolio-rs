use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::use_tree::refers_to_crate_module;

pub struct WorkflowNoInfrastructure;

impl Rule for WorkflowNoInfrastructure {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        if !cx.in_workflow {
            return;
        }
        let Item::Use(item) = item else {
            return;
        };
        if refers_to_crate_module(&item.tree, "infrastructure") {
            cx.report_violation(
                item.use_token.span,
                "workflow-no-infrastructure",
                "ワークフローがインフラを `use` している。必要なものは、ページから値か関数で受け取る"
                    .to_string(),
            );
        }
    }
}

use proc_macro2::Span;
use syn::File;

use super::Rule;
use crate::context::Context;
use crate::naming::get_public_fns;

pub struct QueryServiceEntry;

impl Rule for QueryServiceEntry {
    fn check_file(&self, cx: &mut Context<'_>, file: &File) {
        let Some(module) = cx.query_service_module.clone() else {
            return;
        };
        let entry_name = format!("get_{module}");
        let fns = get_public_fns(&file.items);
        match fns.as_slice() {
            [entry] if entry.sig.ident == entry_name => {}
            [entry] => cx.report_violation(
                entry.sig.ident.span(),
                "query-service-entry",
                format!(
                    "公開関数 `{}` の名前が違う。`{module}.rs` の公開関数は `{entry_name}` にする",
                    entry.sig.ident
                ),
            ),
            _ => cx.report_violation(
                Span::call_site(),
                "query-service-entry",
                format!(
                    "`{module}.rs` の公開関数は `{entry_name}` の 1 つだけにする（今は {} 個）。補助の関数は非公開にする",
                    fns.len()
                ),
            ),
        }
    }
}

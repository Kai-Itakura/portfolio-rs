use syn::Item;

use super::Rule;
use crate::context::Context;
use crate::layer::{LAYERS, Layer};
use crate::use_tree::{imports_only_types, refers_to_crate_module};

/// 使う側の層 → 使ってよい層。自分の層も、使ってよいときは書く
const ALLOWED: &[(Layer, &[Layer])] = &[
    (
        Layer::Page,
        &[
            Layer::Page,
            Layer::Component,
            Layer::Workflow,
            Layer::QueryService,
            Layer::Infrastructure,
        ],
    ),
    // ヘッダーがページへのリンク（href!）を張るため、ページも使ってよい
    (Layer::Component, &[Layer::Component, Layer::Page]),
    (Layer::Workflow, &[Layer::Workflow, Layer::Domain]),
    // 自分の層を書かない：クエリサービスどうしは使わない。組み合わせはページでやる。
    // `super::` で書かれた兄弟は層の名前が出てこず、この表では見つけられないので、
    // query-service-no-sibling でも調べる
    (Layer::QueryService, &[Layer::Domain, Layer::Infrastructure]),
    (
        Layer::Infrastructure,
        &[Layer::Infrastructure, Layer::Domain],
    ),
    (Layer::Domain, &[Layer::Domain]),
];

/// 使う側の層 → 型だけなら使ってよい層
const ALLOWED_TYPES_ONLY: &[(Layer, &[Layer])] = &[
    // 表示用の型（`TimelineItem` など）を引数で受け取るため。関数は呼べない
    (Layer::Component, &[Layer::QueryService]),
];

pub struct LayerDependencies;

impl Rule for LayerDependencies {
    fn check_item(&self, cx: &mut Context<'_>, item: &Item) {
        let Some(from) = cx.layer else {
            return;
        };
        let Item::Use(item) = item else {
            return;
        };
        let allowed = get_allowed_layers(ALLOWED, from);
        let allowed_types_only = get_allowed_layers(ALLOWED_TYPES_ONLY, from);
        for to in LAYERS.iter().copied() {
            if allowed.contains(&to) {
                continue;
            }
            let module = to.to_module_name();
            if allowed_types_only.contains(&to) && imports_only_types(&item.tree, module) {
                continue;
            }
            if refers_to_crate_module(&item.tree, module) {
                cx.report_violation(
                    item.use_token.span,
                    "layer-dependencies",
                    format!(
                        "{}が{}を `use` している。{}が使えるのは、{}{}",
                        from.to_display_name(),
                        to.to_display_name(),
                        from.to_display_name(),
                        to_display_list(allowed),
                        to_types_only_note(allowed_types_only),
                    ),
                );
            }
        }
    }
}

fn get_allowed_layers(table: &'static [(Layer, &[Layer])], from: Layer) -> &'static [Layer] {
    table
        .iter()
        .find(|(layer, _)| *layer == from)
        .map_or(&[], |(_, allowed)| allowed)
}

fn to_display_list(layers: &[Layer]) -> String {
    if layers.is_empty() {
        return "なし".to_string();
    }
    let names: Vec<&str> = layers.iter().map(|layer| layer.to_display_name()).collect();
    names.join("・")
}

fn to_types_only_note(layers: &[Layer]) -> String {
    if layers.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = layers.iter().map(|layer| layer.to_display_name()).collect();
    format!("（{}は型だけ）", names.join("・"))
}

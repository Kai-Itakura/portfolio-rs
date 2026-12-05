use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Page,
    Component,
    Workflow,
    QueryService,
    Infrastructure,
    Domain,
}

pub const LAYERS: &[Layer] = &[
    Layer::Page,
    Layer::Component,
    Layer::Workflow,
    Layer::QueryService,
    Layer::Infrastructure,
    Layer::Domain,
];

impl Layer {
    pub fn to_module_name(self) -> &'static str {
        match self {
            Layer::Page => "app",
            Layer::Component => "components",
            Layer::Workflow => "workflow",
            Layer::QueryService => "query_service",
            Layer::Infrastructure => "infrastructure",
            Layer::Domain => "domain",
        }
    }

    pub fn to_display_name(self) -> &'static str {
        match self {
            Layer::Page => "ページ",
            Layer::Component => "コンポーネント",
            Layer::Workflow => "ワークフロー",
            Layer::QueryService => "クエリサービス",
            Layer::Infrastructure => "インフラ",
            Layer::Domain => "ドメイン",
        }
    }
}

pub fn get_layer(relative: &Path) -> Option<Layer> {
    LAYERS.iter().copied().find(|layer| {
        let module = layer.to_module_name();
        relative.starts_with(Path::new("src").join(module))
            || relative == Path::new("src").join(format!("{module}.rs"))
    })
}

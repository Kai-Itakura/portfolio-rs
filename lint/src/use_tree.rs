use syn::UseTree;

pub fn refers_to_crate_module(tree: &UseTree, module: &str) -> bool {
    match tree {
        UseTree::Path(path) if path.ident == "crate" => starts_with_module(&path.tree, module),
        UseTree::Path(path) if path.ident == "super" => contains_module(&path.tree, module),
        _ => starts_with_module(tree, module),
    }
}

fn starts_with_module(tree: &UseTree, module: &str) -> bool {
    match tree {
        UseTree::Path(path) => path.ident == module,
        UseTree::Name(name) => name.ident == module,
        UseTree::Rename(rename) => rename.ident == module,
        UseTree::Group(group) => group
            .items
            .iter()
            .any(|item| starts_with_module(item, module)),
        UseTree::Glob(_) => false,
    }
}

fn contains_module(tree: &UseTree, module: &str) -> bool {
    match tree {
        UseTree::Path(path) => path.ident == module || contains_module(&path.tree, module),
        UseTree::Name(name) => name.ident == module,
        UseTree::Rename(rename) => rename.ident == module,
        UseTree::Group(group) => group.items.iter().any(|item| contains_module(item, module)),
        UseTree::Glob(_) => false,
    }
}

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

/// `module` から先で取り込んでいる名前が、すべて型（UpperCamelCase）か。
/// `*` やモジュールそのものを取り込んでいると、関数も使えるので型だけとは見なさない
pub fn imports_only_types(tree: &UseTree, module: &str) -> bool {
    let mut names = Vec::new();
    collect_imported_names(tree, module, false, &mut names);
    !names.is_empty()
        && names
            .iter()
            .all(|name| name.as_deref().is_some_and(is_type_name))
}

/// 取り込んだ名前を集める。`*` やモジュールそのものは `None` にする
fn collect_imported_names(
    tree: &UseTree,
    module: &str,
    inside: bool,
    names: &mut Vec<Option<String>>,
) {
    match tree {
        UseTree::Path(path) => {
            collect_imported_names(&path.tree, module, inside || path.ident == module, names);
        }
        UseTree::Name(name) if inside => {
            names.push((name.ident != "self").then(|| name.ident.to_string()))
        }
        UseTree::Name(name) if name.ident == module => names.push(None),
        UseTree::Rename(rename) if inside => {
            names.push((rename.ident != "self").then(|| rename.ident.to_string()))
        }
        UseTree::Rename(rename) if rename.ident == module => names.push(None),
        UseTree::Glob(_) if inside => names.push(None),
        UseTree::Group(group) => {
            for item in &group.items {
                collect_imported_names(item, module, inside, names);
            }
        }
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => {}
    }
}

/// UpperCamelCase なら型と見なす。定数（SCREAMING_SNAKE_CASE）は含めない
fn is_type_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_uppercase())
        && !name.contains('_')
        && name.chars().any(|c| c.is_ascii_lowercase())
}

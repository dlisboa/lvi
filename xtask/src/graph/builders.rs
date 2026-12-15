//! Build the three graphs from a [`Project`].

use std::collections::HashMap;

use super::analysis::{ItemId, Project};
use super::model::{EdgeSet, Graph, Node};
use super::source::{Kind, Owner, Region};

/// Nodes are modules (files). `A -> B` means that A uses a name that B defines.
pub fn modules(project: &Project) -> Graph {
    let nodes = project
        .files
        .iter()
        .map(|file| Node {
            label: file
                .module
                .rsplit("::")
                .next()
                .unwrap_or(&file.module)
                .to_string(),
            sub: file
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&file.path)
                .to_string(),
            group: file.top.clone(),
            group_label: file.top.clone(),
            color: project.color(&file.top),
            detail: format!("{} ({})", file.module, file.path),
        })
        .collect();
    let mut edges = EdgeSet::default();
    for r in &project.refs {
        let Some(def) = r.def else {
            continue;
        };
        let skip = r.is_def
            || def.module
            || project.in_test(r.file, r.start)
            || project.in_test(def.file, def.offset);
        if !skip {
            edges.add(r.file, def.file, "use");
        }
    }
    Graph {
        title: "Modules".to_string(),
        subtitle:
            "A node is a module. An arrow A \u{2192} B means that A uses a name that B defines."
                .to_string(),
        nodes,
        edges: edges.finish(),
    }
}

/// The qualified name of an item: its module path and its name.
fn qualified(project: &Project, id: ItemId) -> String {
    let file = &project.files[id.0];
    let item = project.item(id);
    let mut parts = vec![file.module.clone()];
    parts.extend(item.mods.iter().cloned());
    parts.push(item.name.clone());
    parts.join("::")
}

/// The type that a method belongs to: the self type of its `impl`, or its trait.
fn owner_type(project: &Project, id: ItemId) -> Option<ItemId> {
    let source = &project.files[id.0].source;
    match project.item(id).owner {
        Owner::Impl(n) => {
            let name = source.impls[n].self_name.as_ref()?;
            project.item_named_by(id.0, name.start)
        }
        Owner::Trait(t) => Some((id.0, t)),
        Owner::None => None,
    }
}

/// The ids of all items for which `keep` is true, outside test code.
fn collect(project: &Project, keep: impl Fn(Kind) -> bool) -> Vec<ItemId> {
    let mut ids = Vec::new();
    for (f, file) in project.files.iter().enumerate() {
        for (i, item) in file.source.items.iter().enumerate() {
            if keep(item.kind) && !item.test {
                ids.push((f, i));
            }
        }
    }
    ids
}

fn line_detail(project: &Project, id: ItemId, text: &str) -> String {
    let file = &project.files[id.0];
    let line = file.source.line_of(project.item(id).name_span.start);
    format!("{text} ({}:{line})", file.path)
}

/// Nodes are structs, enums, unions, traits and type aliases.
/// `A -> B` means that A has a field of type B, that a method of A takes or
/// returns B, or that A implements the trait B.
pub fn types(project: &Project) -> Graph {
    let ids = collect(project, Kind::is_type);
    let index: HashMap<ItemId, usize> = ids.iter().enumerate().map(|(n, id)| (*id, n)).collect();
    let nodes = ids
        .iter()
        .map(|id| {
            let file = &project.files[id.0];
            let item = project.item(*id);
            Node {
                label: item.name.clone(),
                sub: file.module.clone(),
                group: file.top.clone(),
                group_label: file.top.clone(),
                color: project.color(&file.top),
                detail: line_detail(
                    project,
                    *id,
                    &format!("{} {}", item.kind.label(), qualified(project, *id)),
                ),
            }
        })
        .collect();
    let mut edges = EdgeSet::default();
    for r in &project.refs {
        let Some(target) = r
            .def
            .filter(|_| !r.is_def)
            .and_then(|d| project.target_item(d))
        else {
            continue;
        };
        let Some(&to) = index.get(&target) else {
            continue;
        };
        if let Some((from, kind)) = type_user(project, r.file, r.start)
            && let Some(&from) = index.get(&from)
        {
            edges.add(from, to, kind);
        }
    }
    for (f, file) in project.files.iter().enumerate() {
        for block in file.source.impls.iter().filter(|b| !b.test) {
            let named = |span: &Option<std::ops::Range<usize>>| {
                span.as_ref()
                    .and_then(|s| project.item_named_by(f, s.start))
            };
            if let (Some(a), Some(b)) = (named(&block.self_name), named(&block.trait_name))
                && let (Some(&a), Some(&b)) = (index.get(&a), index.get(&b))
            {
                edges.add(a, b, "impl");
            }
        }
    }
    Graph {
        title: "Types".to_string(),
        subtitle: "A node is a type. An arrow A \u{2192} B means that A has a field of type B, a method of A takes or returns B, or A implements B."
            .to_string(),
        nodes,
        edges: edges.finish(),
    }
}

/// The type that owns the use at byte `at` of a file, and the kind of the use.
/// A use in a function body or outside any item has no owner type.
fn type_user(project: &Project, file: usize, at: usize) -> Option<(ItemId, &'static str)> {
    let source = &project.files[file].source;
    if source.in_test(at) {
        return None;
    }
    let inner = source.enclosing(at)?;
    let id = (file, inner);
    match source.items[inner].kind {
        Kind::Struct | Kind::Enum | Kind::Union => Some((id, "field")),
        Kind::Alias => Some((id, "alias")),
        Kind::Trait => Some((id, "bound")),
        Kind::Fn => {
            let kind = match source.region(inner, at) {
                Region::Body => return None,
                Region::Params => "param",
                Region::Return => "return",
                Region::Other => "bound",
            };
            Some((owner_type(project, id)?, kind))
        }
    }
}

/// Nodes are functions and methods. `A -> B` means that A calls B.
/// A method is in the group of its type. A free function is in the group of
/// its module.
pub fn functions(project: &Project) -> Graph {
    let ids = collect(project, |kind| kind == Kind::Fn);
    let index: HashMap<ItemId, usize> = ids.iter().enumerate().map(|(n, id)| (*id, n)).collect();
    let nodes = ids.iter().map(|id| function_node(project, *id)).collect();
    let mut edges = EdgeSet::default();
    for r in &project.refs {
        let Some(target) = r
            .def
            .filter(|_| !r.is_def)
            .and_then(|d| project.target_item(d))
        else {
            continue;
        };
        let source = &project.files[r.file].source;
        let caller = source
            .enclosing(r.start)
            .filter(|i| source.items[*i].kind == Kind::Fn)
            .map(|i| (r.file, i));
        if let (Some(&to), Some(&from)) = (index.get(&target), caller.and_then(|c| index.get(&c))) {
            edges.add(from, to, "call");
        }
    }
    Graph {
        title: "Functions".to_string(),
        subtitle: "A node is a function. An arrow A \u{2192} B means that A calls B. A group is a type, or a module for free functions."
            .to_string(),
        nodes,
        edges: edges.finish(),
    }
}

fn function_node(project: &Project, id: ItemId) -> Node {
    let file = &project.files[id.0];
    let item = project.item(id);
    let (group, group_label, home) = match owner_type(project, id) {
        Some(owner) => (
            format!("type {}", qualified(project, owner)),
            project.item(owner).name.clone(),
            owner.0,
        ),
        None => {
            let mut path = vec![file.module.clone()];
            path.extend(item.mods.iter().cloned());
            let path = path.join("::");
            (format!("mod {path}"), path, id.0)
        }
    };
    let top = &project.files[home].top;
    Node {
        label: item.name.clone(),
        sub: group_label.clone(),
        group,
        group_label: group_label.clone(),
        color: project.color(top),
        detail: line_detail(project, id, &format!("fn {group_label}::{}", item.name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::analysis::testing::project;

    const A: &str = "\
pub struct Buffer;
pub struct Cursor { buf: Buffer }
pub trait Draw { fn draw(&self, c: Cursor); }
pub struct Editor { cursor: Cursor }
impl Draw for Editor { fn draw(&self, c: Cursor) { helper(); } }
impl Editor { pub fn open(&self, b: Buffer) -> Cursor { helper(); loud() } }
fn helper() {}
fn loud() { helper(); }
#[cfg(test)]
mod tests { fn check() { helper(); } }
";
    const B: &str = "fn main() { loud(); }\nstruct Unrelated;\n";

    fn index_of(graph: &Graph, label: &str) -> usize {
        graph
            .nodes
            .iter()
            .position(|n| n.label == label)
            .expect("node")
    }

    fn edge<'a>(graph: &'a Graph, from: &str, to: &str) -> Option<&'a crate::graph::model::Edge> {
        let (from, to) = (index_of(graph, from), index_of(graph, to));
        graph.edges.iter().find(|e| e.from == from && e.to == to)
    }

    #[test]
    fn module_graph_counts_uses_across_files() {
        let graph = modules(&project(&[("src/a.rs", A), ("src/b.rs", B)]));
        assert_eq!(graph.nodes.len(), 2);
        let used = edge(&graph, "b", "a").expect("b uses a");
        assert_eq!(used.weight, 1);
        assert!(edge(&graph, "a", "b").is_none());
    }

    #[test]
    fn type_graph_has_fields_signatures_and_impls() {
        let graph = types(&project(&[("src/a.rs", A), ("src/b.rs", B)]));
        assert_eq!(
            edge(&graph, "Cursor", "Buffer").expect("field").kinds["field"],
            1
        );
        let kinds = &edge(&graph, "Editor", "Cursor").expect("edge").kinds;
        assert_eq!((kinds["field"], kinds["param"], kinds["return"]), (1, 1, 1));
        assert_eq!(
            edge(&graph, "Draw", "Cursor").expect("trait method").kinds["param"],
            1
        );
        assert_eq!(
            edge(&graph, "Editor", "Buffer").expect("param").kinds["param"],
            1
        );
        assert_eq!(
            edge(&graph, "Editor", "Draw").expect("impl").kinds["impl"],
            1
        );
        assert!(edge(&graph, "Unrelated", "Buffer").is_none());
    }

    #[test]
    fn type_graph_ignores_bodies_and_tests() {
        let graph = types(&project(&[("src/a.rs", A)]));
        assert_eq!(graph.nodes.len(), 4);
        assert_eq!(graph.edges.iter().map(|e| e.weight).sum::<u32>(), 7);
    }

    #[test]
    fn call_graph_groups_methods_by_type() {
        let graph = functions(&project(&[("src/a.rs", A), ("src/b.rs", B)]));
        assert_eq!(edge(&graph, "main", "loud").expect("call").weight, 1);
        assert_eq!(edge(&graph, "loud", "helper").expect("call").weight, 1);
        assert_eq!(edge(&graph, "open", "helper").expect("call").weight, 1);
        assert_eq!(edge(&graph, "open", "loud").expect("call").weight, 1);
        assert!(
            graph.nodes.iter().all(|n| n.label != "check"),
            "test code is left out"
        );
        let open = &graph.nodes[index_of(&graph, "open")];
        assert_eq!(open.group_label, "Editor");
        let helper = &graph.nodes[index_of(&graph, "helper")];
        assert_eq!(helper.group_label, "a");
        let calls_from_impl_draw = graph
            .edges
            .iter()
            .filter(|e| graph.nodes[e.from].label == "draw")
            .count();
        assert_eq!(calls_from_impl_draw, 1);
    }
}

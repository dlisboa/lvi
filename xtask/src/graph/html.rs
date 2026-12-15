//! The HTML explainer: all three graphs in one self-contained page.
//!
//! `explainer.html` holds the text, the style sheet and the viewer script. This
//! module fills it with the layout and the metrics of each graph as JSON. The
//! page needs no network and no other file.

use std::fmt::Write;

use super::json::quote;
use super::layout::Placed;
use super::model::{Graph, Metrics};
use super::svg::Style;

/// The page, with `__DATA__` and `__COMMIT__` to fill.
const TEMPLATE: &str = include_str!("explainer.html");

/// One graph, laid out and measured.
pub struct Drawn {
    /// `modules`, `types` or `functions`.
    pub key: &'static str,
    /// The graph.
    pub graph: Graph,
    /// The metrics of the graph.
    pub metrics: Metrics,
    /// The positions and bubbles.
    pub placed: Placed,
    /// The radius of each node.
    pub visual: Vec<f64>,
    /// How the graph is drawn.
    pub style: Style,
}

/// Build the page. `tops` are the names of the colors. `commit` says which
/// version of the code the page shows.
pub fn page(drawn: &[Drawn], tops: &[String], commit: &str) -> String {
    let graphs: Vec<String> = drawn
        .iter()
        .map(|d| format!("{}:{}", quote(d.key), graph_json(d, tops)))
        .collect();
    let data = format!("{{\"graphs\":{{{}}}}}", graphs.join(","));
    // A `</script` in a string would end the script early. `<\/` is the same
    // text for JSON.
    let data = data.replace("</", "<\\/");
    TEMPLATE
        .replace("__COMMIT__", &escape_html(commit))
        .replace("__DATA__", &data)
}

fn graph_json(d: &Drawn, tops: &[String]) -> String {
    let (group_of, first) = d.graph.group_indices();
    let mut members = vec![0usize; first.len()];
    for g in &group_of {
        members[*g] += 1;
    }
    let groups: Vec<String> = first
        .iter()
        .enumerate()
        .map(|(g, node)| {
            let bubble = d.placed.bubbles[g].map_or("null".to_string(), |b| {
                format!("[{:.1},{:.1},{:.1}]", b.center.0, b.center.1, b.radius)
            });
            format!(
                "{{\"l\":{},\"c\":{},\"b\":{bubble},\"n\":{}}}",
                quote(&d.graph.nodes[*node].group_label),
                d.graph.nodes[*node].color,
                members[g]
            )
        })
        .collect();
    let mut nodes = String::new();
    for (i, node) in d.graph.nodes.iter().enumerate() {
        if i > 0 {
            nodes.push(',');
        }
        let (x, y) = d.placed.pos[i];
        let _ = write!(
            nodes,
            "{{\"l\":{},\"s\":{},\"g\":{},\"d\":{},\"c\":{},\"x\":{x:.1},\"y\":{y:.1},\"r\":{:.1},\"fi\":{},\"fo\":{},\"b\":{},\"cl\":{:.4},\"lab\":{}}}",
            quote(&node.label),
            quote(&node.sub),
            group_of[i],
            quote(&node.detail),
            node.color,
            d.visual[i],
            d.metrics.fan_in[i],
            d.metrics.fan_out[i],
            d.metrics.blast[i],
            d.metrics.closeness[i],
            u8::from(d.metrics.fan_in[i] >= d.style.label_min_fan_in),
        );
    }
    let edges: Vec<String> = d
        .graph
        .edges
        .iter()
        .map(|e| {
            let kinds: Vec<String> = e
                .kinds
                .iter()
                .map(|(k, n)| format!("{}:{n}", quote(k)))
                .collect();
            format!("[{},{},{},{{{}}}]", e.from, e.to, e.weight, kinds.join(","))
        })
        .collect();
    let tops: Vec<String> = tops.iter().map(|t| quote(t)).collect();
    format!(
        "{{\"title\":{},\"subtitle\":{},\"size\":[{:.1},{:.1}],\"font\":{},\"showSub\":{},\"tops\":[{}],\"groups\":[{}],\"nodes\":[{nodes}],\"edges\":[{}]}}",
        quote(&d.graph.title),
        quote(&d.graph.subtitle),
        d.placed.size.0,
        d.placed.size.1,
        d.style.font,
        d.style.show_sub,
        tops.join(","),
        groups.join(","),
        edges.join(","),
    )
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::json::{self, Value};
    use crate::graph::model::{EdgeSet, Node};

    fn drawn() -> Drawn {
        let node = |label: &str, group: &str| Node {
            label: label.to_string(),
            sub: String::new(),
            group: group.to_string(),
            group_label: group.to_string(),
            color: 0,
            detail: format!("{label} </script>"),
        };
        let mut edges = EdgeSet::default();
        edges.add(0, 1, "use");
        let graph = Graph {
            title: "T".to_string(),
            subtitle: "S".to_string(),
            nodes: vec![node("a", "g"), node("b", "g")],
            edges: edges.finish(),
        };
        let metrics = graph.metrics();
        let placed = crate::graph::layout::place(&[0, 0], &[5.0, 5.0], &[(0, 1, 1.0)]);
        Drawn {
            key: "modules",
            graph,
            metrics,
            placed,
            visual: vec![5.0, 7.0],
            style: Style {
                base: 5.0,
                scale: 2.0,
                cap: 20.0,
                font: 10.0,
                show_sub: false,
                label_min_fan_in: 0,
                notes: vec![],
            },
        }
    }

    #[test]
    fn page_holds_valid_json_data() {
        let html = page(&[drawn()], &["core".to_string()], "abc123");
        assert!(!html.contains("__DATA__") && !html.contains("__COMMIT__"));
        let start = html.find("id=\"graph-data\">").expect("data tag") + "id=\"graph-data\">".len();
        let end = start + html[start..].find("</script>").expect("end of data");
        let value = json::parse(&html[start..end]).expect("valid json");
        let graph = value
            .get("graphs")
            .and_then(|g| g.get("modules"))
            .expect("graph");
        let nodes = graph.get("nodes").and_then(Value::as_array).expect("nodes");
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].get("detail"), None);
        assert_eq!(
            nodes[0].get("d").and_then(Value::as_str),
            Some("a </script>")
        );
        assert_eq!(
            graph.get("edges").and_then(Value::as_array).map(<[_]>::len),
            Some(1)
        );
        assert!(html.contains("abc123"));
    }

    #[test]
    fn template_ids_are_unique() {
        // `getElementById` takes the first match. A section id that equals the
        // id of the data tag once made the page read prose as JSON.
        let mut ids: Vec<&str> = TEMPLATE
            .split(" id=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "an id is used twice");
        assert!(TEMPLATE.contains("__DATA__") && TEMPLATE.contains("__COMMIT__"));
    }

    #[test]
    fn data_cannot_end_the_script() {
        let html = page(&[drawn()], &[], "x");
        let start = html.find("id=\"graph-data\">").expect("data tag");
        let after = &html[start..];
        assert_eq!(
            after.matches("</script>").count(),
            1 + 1,
            "only the data tag and the code tag end"
        );
    }
}

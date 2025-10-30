use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::types::{GraphEdge, GraphNode, LayoutConfig, LayoutResult, PositionedNode};

pub fn hierarchical_layout(
    nodes: &[GraphNode],
    edges: &[GraphEdge],
    config: &LayoutConfig,
) -> LayoutResult {
    if nodes.is_empty() {
        return LayoutResult::default();
    }

    let node_lookup: HashMap<String, GraphNode> = nodes
        .iter()
        .cloned()
        .map(|node| (node.id.clone(), node))
        .collect();

    let mut adjacency: HashMap<String, Vec<String>> = node_lookup
        .keys()
        .cloned()
        .map(|id| (id, Vec::new()))
        .collect();

    let mut indegree: HashMap<String, usize> =
        node_lookup.keys().cloned().map(|id| (id, 0)).collect();

    for edge in edges {
        if !node_lookup.contains_key(&edge.source) || !node_lookup.contains_key(&edge.target) {
            continue;
        }

        if let Some(list) = adjacency.get_mut(&edge.source) {
            list.push(edge.target.clone());
        }

        if let Some(entry) = indegree.get_mut(&edge.target) {
            *entry += 1;
        }
    }

    let mut queue = VecDeque::new();
    let mut layer_by_node: HashMap<String, usize> = HashMap::new();
    let mut topo_order: Vec<String> = Vec::with_capacity(nodes.len());

    for (id, degree) in indegree.iter() {
        if *degree == 0 {
            queue.push_back(id.clone());
            layer_by_node.insert(id.clone(), 0);
        }
    }

    while let Some(node_id) = queue.pop_front() {
        topo_order.push(node_id.clone());
        let current_layer = *layer_by_node.get(&node_id).unwrap_or(&0);

        if let Some(neighbors) = adjacency.get(&node_id) {
            for neighbor in neighbors {
                if let Some(entry) = layer_by_node.get_mut(neighbor) {
                    if *entry < current_layer + 1 {
                        *entry = current_layer + 1;
                    }
                } else {
                    layer_by_node.insert(neighbor.clone(), current_layer + 1);
                }

                if let Some(incoming) = indegree.get_mut(neighbor) {
                    if *incoming > 0 {
                        *incoming -= 1;
                        if *incoming == 0 {
                            queue.push_back(neighbor.clone());
                        }
                    }
                }
            }
        }
    }

    let processed: HashSet<String> = topo_order.iter().cloned().collect();
    for node in nodes {
        if !processed.contains(&node.id) {
            layer_by_node.entry(node.id.clone()).or_insert(0);
            topo_order.push(node.id.clone());
        }
    }

    let mut layers: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for node_id in topo_order {
        let layer_index = *layer_by_node.get(&node_id).unwrap_or(&0);
        layers
            .entry(layer_index)
            .or_insert_with(Vec::new)
            .push(node_id);
    }

    struct LayerLayout {
        nodes: Vec<String>,
        max_width: f32,
        total_height_with_spacing: f32,
    }

    let vertical_gap = config.vertical_spacing.max(0.0);
    let horizontal_gap = config.horizontal_spacing.max(0.0);

    let mut layer_data: Vec<LayerLayout> = Vec::new();
    for (_layer_index, node_ids) in layers.into_iter() {
        let mut max_width = 0.0_f32;
        let mut total_height = 0.0_f32;

        for node_id in &node_ids {
            if let Some(node) = node_lookup.get(node_id) {
                let width = config.width_for(node);
                let height = config.height_for(node);
                max_width = max_width.max(width);
                total_height += height;
            }
        }

        let node_count = node_ids.len();
        let total_height_with_spacing = if node_count > 1 {
            total_height + vertical_gap * (node_count as f32 - 1.0)
        } else {
            total_height
        };

        layer_data.push(LayerLayout {
            nodes: node_ids,
            max_width,
            total_height_with_spacing,
        });
    }

    let mut total_layout_width = 0.0_f32;
    for (idx, layer) in layer_data.iter().enumerate() {
        total_layout_width += layer.max_width;
        if idx > 0 {
            total_layout_width += horizontal_gap;
        }
    }

    let mut x_cursor = ((config.canvas_width - total_layout_width).max(0.0)) / 2.0;
    let mut positioned_nodes: Vec<PositionedNode> = Vec::new();

    for layer in layer_data {
        let layer_width = layer.max_width.max(config.default_node_width);
        let total_height_with_spacing = layer.total_height_with_spacing.max(0.0);
        let mut y_cursor = ((config.canvas_height - total_height_with_spacing).max(0.0)) / 2.0;

        for (index, node_id) in layer.nodes.iter().enumerate() {
            if let Some(node) = node_lookup.get(node_id) {
                let width = config.width_for(node);
                let height = config.height_for(node);

                let centered_x = x_cursor + (layer_width - width) / 2.0;
                positioned_nodes.push(PositionedNode {
                    id: node.id.clone(),
                    x: centered_x,
                    y: y_cursor,
                    width,
                    height,
                });

                if index + 1 < layer.nodes.len() {
                    y_cursor += height + vertical_gap;
                }
            }
        }

        x_cursor += layer_width + horizontal_gap;
    }

    LayoutResult {
        nodes: positioned_nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn base_config() -> LayoutConfig {
        LayoutConfig {
            canvas_width: 1200.0,
            canvas_height: 800.0,
            horizontal_spacing: 220.0,
            vertical_spacing: 160.0,
            default_node_width: 180.0,
            default_node_height: 80.0,
        }
    }

    fn make_node(id: &str) -> GraphNode {
        GraphNode {
            id: id.to_string(),
            width: 180.0,
            height: 80.0,
            position: None,
        }
    }

    fn make_edge(source: &str, target: &str) -> GraphEdge {
        GraphEdge {
            source: source.to_string(),
            target: target.to_string(),
        }
    }

    #[test]
    fn linear_flow_positions_increase_horizontally() {
        let nodes = vec![make_node("n1"), make_node("n2"), make_node("n3")];
        let edges = vec![make_edge("n1", "n2"), make_edge("n2", "n3")];

        let result = hierarchical_layout(&nodes, &edges, &base_config());

        assert_eq!(result.nodes.len(), 3);
        let ids: Vec<_> = result.nodes.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, vec!["n1", "n2", "n3"]);

        let x_positions: Vec<f32> = result.nodes.iter().map(|n| n.x).collect();
        assert!(x_positions[0] < x_positions[1] && x_positions[1] < x_positions[2]);

        let y_positions: Vec<f32> = result.nodes.iter().map(|n| n.y).collect();
        let epsilon = 1e-3;
        assert!((y_positions[0] - y_positions[1]).abs() < epsilon);
        assert!((y_positions[1] - y_positions[2]).abs() < epsilon);
    }

    #[test]
    fn branching_flow_shares_layer_and_applies_vertical_spacing() {
        let nodes = vec![
            make_node("start"),
            make_node("choice-a"),
            make_node("choice-b"),
            make_node("end"),
        ];
        let edges = vec![
            make_edge("start", "choice-a"),
            make_edge("start", "choice-b"),
            make_edge("choice-a", "end"),
            make_edge("choice-b", "end"),
        ];

        let result = hierarchical_layout(&nodes, &edges, &base_config());
        assert_eq!(result.nodes.len(), 4);

        let mut layer_by_id: HashMap<&str, usize> = HashMap::new();
        for node in &result.nodes {
            if node.id == "start" {
                layer_by_id.insert("start", 0);
            } else if node.id == "end" {
                layer_by_id.insert("end", 2);
            } else {
                layer_by_id.insert(node.id.as_str(), 1);
            }
        }

        // Extract x positions to ensure middle layer aligns.
        let start_x = result
            .nodes
            .iter()
            .find(|n| n.id == "start")
            .map(|n| n.x)
            .expect("start node");
        let end_x = result
            .nodes
            .iter()
            .find(|n| n.id == "end")
            .map(|n| n.x)
            .expect("end node");
        let middle_xs: Vec<f32> = result
            .nodes
            .iter()
            .filter(|n| n.id == "choice-a" || n.id == "choice-b")
            .map(|n| n.x)
            .collect();

        assert!(middle_xs.len() == 2);
        assert!(middle_xs.iter().all(|x| *x > start_x && *x < end_x));

        let mut middle_ys: Vec<f32> = result
            .nodes
            .iter()
            .filter(|n| n.id == "choice-a" || n.id == "choice-b")
            .map(|n| n.y)
            .collect();
        middle_ys.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let expected_gap = 80.0 + base_config().vertical_spacing;
        let actual_gap = (middle_ys[1] - middle_ys[0]).abs();
        assert!(
            (actual_gap - expected_gap).abs() < 1.0,
            "expected roughly {} gap, got {}",
            expected_gap,
            actual_gap
        );
    }
}

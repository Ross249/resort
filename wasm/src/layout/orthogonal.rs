use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

use super::types::{GraphEdge, GraphNode, LayoutConfig, LayoutResult, PositionedNode};

pub fn orthogonal_layout(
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

    for edge in edges {
        if !node_lookup.contains_key(&edge.source) || !node_lookup.contains_key(&edge.target) {
            continue;
        }

        if let Some(list) = adjacency.get_mut(&edge.source) {
            if !list.contains(&edge.target) {
                list.push(edge.target.clone());
            }
        }

        if let Some(list) = adjacency.get_mut(&edge.target) {
            if !list.contains(&edge.source) {
                list.push(edge.source.clone());
            }
        }
    }

    let mut visited: HashSet<String> = HashSet::new();
    let mut ordered_nodes: Vec<GraphNode> = Vec::with_capacity(nodes.len());

    while ordered_nodes.len() < nodes.len() {
        let next_start = adjacency
            .keys()
            .filter(|id| !visited.contains(*id))
            .max_by_key(|id| {
                adjacency
                    .get(*id)
                    .map(|neighbors| neighbors.len())
                    .unwrap_or(0)
            })
            .cloned()
            .unwrap_or_else(|| {
                node_lookup
                    .keys()
                    .find(|id| !visited.contains(*id))
                    .cloned()
                    .expect("At least one unvisited node must exist")
            });

        let mut queue = VecDeque::new();
        queue.push_back(next_start.clone());

        while let Some(node_id) = queue.pop_front() {
            if !visited.insert(node_id.clone()) {
                continue;
            }

            if let Some(node) = node_lookup.get(&node_id) {
                ordered_nodes.push(node.clone());
            }

            let mut neighbors = adjacency.get(&node_id).cloned().unwrap_or_default();

            neighbors.sort_by_key(|neighbor| {
                Reverse(adjacency.get(neighbor).map(|list| list.len()).unwrap_or(0))
            });

            for neighbor in neighbors {
                if !visited.contains(&neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
    }

    let horizontal_gap = config.horizontal_spacing.max(0.0);
    let vertical_gap = config.vertical_spacing.max(0.0);

    let node_dimensions: Vec<(GraphNode, f32, f32)> = ordered_nodes
        .into_iter()
        .map(|node| {
            let width = config.width_for(&node).max(1.0);
            let height = config.height_for(&node).max(1.0);
            (node, width, height)
        })
        .collect();

    let count = node_dimensions.len();
    let avg_width = node_dimensions
        .iter()
        .map(|(_, width, _)| *width)
        .sum::<f32>()
        / count as f32;
    let avg_height = node_dimensions
        .iter()
        .map(|(_, _, height)| *height)
        .sum::<f32>()
        / count as f32;

    let canvas_width = config.canvas_width.max(1.0);
    let canvas_height = config.canvas_height.max(1.0);

    let mut best_columns = 1usize;
    let mut best_score = f32::MAX;

    for columns in 1..=count {
        let rows = (count + columns - 1) / columns;

        let total_width =
            columns as f32 * avg_width + horizontal_gap * (columns.saturating_sub(1) as f32);
        let total_height =
            rows as f32 * avg_height + vertical_gap * (rows.saturating_sub(1) as f32);

        let width_ratio = total_width / canvas_width;
        let height_ratio = total_height / canvas_height;
        let overflow = width_ratio.max(height_ratio);
        let area_ratio = (total_width * total_height) / (canvas_width * canvas_height);
        let score = overflow * 10.0 + area_ratio;

        if score < best_score {
            best_score = score;
            best_columns = columns;
        }
    }

    let columns = best_columns.max(1);
    let rows = (count + columns - 1) / columns;

    let mut row_heights: Vec<f32> = Vec::with_capacity(rows);
    let mut row_widths: Vec<f32> = Vec::with_capacity(rows);

    for row in 0..rows {
        let start = row * columns;
        let end = ((row + 1) * columns).min(count);
        let slice = &node_dimensions[start..end];

        let mut row_width = 0.0_f32;
        let mut row_max_height = 0.0_f32;
        for (_, width, height) in slice {
            row_width += *width;
            row_max_height = row_max_height.max(*height);
        }

        if slice.len() > 1 {
            row_width += horizontal_gap * (slice.len() as f32 - 1.0);
        }

        row_widths.push(row_width);
        row_heights.push(row_max_height);
    }

    let total_height = row_heights
        .iter()
        .map(|height| height.max(config.default_node_height))
        .sum::<f32>()
        + vertical_gap * (rows.saturating_sub(1) as f32);
    let mut y_cursor = ((config.canvas_height - total_height).max(0.0)) / 2.0;

    let mut positioned_nodes: Vec<PositionedNode> = Vec::with_capacity(count);

    for row in 0..rows {
        let start = row * columns;
        let end = ((row + 1) * columns).min(count);
        let slice = &node_dimensions[start..end];

        let row_height = row_heights[row].max(config.default_node_height);
        let row_width = row_widths[row];
        let mut x_cursor = ((config.canvas_width - row_width).max(0.0)) / 2.0;

        for (index, (node, width, height)) in slice.iter().enumerate() {
            let width = *width;
            let height = *height;
            let y_offset = ((row_height - height).max(0.0)) / 2.0;

            positioned_nodes.push(PositionedNode {
                id: node.id.clone(),
                x: x_cursor,
                y: y_cursor + y_offset,
                width,
                height,
            });

            if index + 1 < slice.len() {
                x_cursor += width + horizontal_gap;
            }
        }

        y_cursor += row_height;
        if row + 1 < rows {
            y_cursor += vertical_gap;
        }
    }

    LayoutResult {
        nodes: positioned_nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn empty_graph_returns_default() {
        let result = orthogonal_layout(&[], &[], &base_config());
        assert!(result.nodes.is_empty());
    }

    #[test]
    fn single_node_is_centered() {
        let config = base_config();
        let nodes = vec![make_node("n1")];
        let result = orthogonal_layout(&nodes, &[], &config);

        assert_eq!(result.nodes.len(), 1);
        let node = &result.nodes[0];
        let expected_x = (config.canvas_width - node.width) / 2.0;
        let expected_y = (config.canvas_height - node.height) / 2.0;
        let epsilon = 1e-3;
        assert!((node.x - expected_x).abs() < epsilon);
        assert!((node.y - expected_y).abs() < epsilon);
    }

    #[test]
    fn connected_nodes_align_on_grid() {
        let config = base_config();
        let nodes = vec![
            make_node("n1"),
            make_node("n2"),
            make_node("n3"),
            make_node("n4"),
            make_node("n5"),
            make_node("n6"),
        ];

        let edges = vec![
            make_edge("n1", "n2"),
            make_edge("n2", "n3"),
            make_edge("n1", "n4"),
            make_edge("n2", "n5"),
            make_edge("n3", "n6"),
            make_edge("n4", "n5"),
            make_edge("n5", "n6"),
        ];

        let result = orthogonal_layout(&nodes, &edges, &config);
        assert_eq!(result.nodes.len(), 6);

        let epsilon = 1e-3;

        let mut rows: Vec<Vec<&PositionedNode>> = Vec::new();
        for node in &result.nodes {
            if let Some(row) = rows
                .iter_mut()
                .find(|group| (group[0].y - node.y).abs() < epsilon)
            {
                row.push(node);
            } else {
                rows.push(vec![node]);
            }
        }

        rows.sort_by(|a, b| a[0].y.partial_cmp(&b[0].y).unwrap());
        assert!(rows.len() >= 2);

        let first_row = &rows[0];
        let second_row = &rows[1];

        for node in first_row.iter() {
            assert!((node.y - first_row[0].y).abs() < epsilon);
        }

        assert!(second_row[0].y > first_row[0].y + config.default_node_height * 0.5);

        let row_with_multiple = if first_row.len() >= 2 {
            first_row
        } else {
            second_row
        };

        if row_with_multiple.len() >= 2 {
            let x_gap = (row_with_multiple[1].x - row_with_multiple[0].x).abs();
            let expected_gap = config.default_node_width + config.horizontal_spacing;
            assert!((x_gap - expected_gap).abs() < 1.0);
        }
    }

    #[test]
    fn layout_stays_within_canvas_bounds() {
        let config = base_config();
        let mut nodes = Vec::new();
        for idx in 1..=10 {
            nodes.push(make_node(&format!("n{idx}")));
        }

        let edges = vec![
            make_edge("n1", "n2"),
            make_edge("n2", "n3"),
            make_edge("n3", "n4"),
            make_edge("n4", "n5"),
            make_edge("n5", "n6"),
            make_edge("n6", "n7"),
            make_edge("n7", "n8"),
            make_edge("n8", "n9"),
            make_edge("n9", "n10"),
        ];

        let result = orthogonal_layout(&nodes, &edges, &config);
        assert_eq!(result.nodes.len(), 10);

        let min_x = result
            .nodes
            .iter()
            .map(|node| node.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = result
            .nodes
            .iter()
            .map(|node| node.x + node.width)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = result
            .nodes
            .iter()
            .map(|node| node.y)
            .fold(f32::INFINITY, f32::min);
        let max_y = result
            .nodes
            .iter()
            .map(|node| node.y + node.height)
            .fold(f32::NEG_INFINITY, f32::max);

        assert!(min_x >= 0.0);
        assert!(min_y >= 0.0);
        assert!(max_x <= config.canvas_width + 1.0);
        assert!(max_y <= config.canvas_height + 1.0);
    }
}

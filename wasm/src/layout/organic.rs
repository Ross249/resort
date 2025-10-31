use std::collections::HashMap;

use crate::layout::types::{
    GraphEdge, GraphNode, LayoutConfig, LayoutResult, Point, PositionedNode,
};

const MAX_ITERATIONS: usize = 80;
const INITIAL_TEMPERATURE: f32 = 120.0;
const COOLING_FACTOR: f32 = 0.92;
const EPSILON: f32 = 1e-4;

pub fn organic_layout(
    nodes: &[GraphNode],
    edges: &[GraphEdge],
    config: &LayoutConfig,
) -> LayoutResult {
    if nodes.is_empty() {
        return LayoutResult::default();
    }

    let node_count = nodes.len();
    let mut index_by_id: HashMap<&str, usize> = HashMap::with_capacity(node_count);
    for (i, node) in nodes.iter().enumerate() {
        index_by_id.insert(node.id.as_str(), i);
    }

    let area = config.canvas_width.max(1.0) * config.canvas_height.max(1.0);
    let k = (area / node_count as f32).sqrt().max(1.0);
    let mut positions: Vec<Point> = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            if let Some(position) = node.position {
                Point {
                    x: position.x.clamp(0.0, config.canvas_width),
                    y: position.y.clamp(0.0, config.canvas_height),
                }
            } else {
                initialize_position(i, node_count, config)
            }
        })
        .collect();

    let mut temperature =
        INITIAL_TEMPERATURE.min(config.canvas_width.max(config.canvas_height) / 2.0);
    let mut displacements = vec![Point { x: 0.0, y: 0.0 }; node_count];

    for _ in 0..MAX_ITERATIONS {
        // reset displacements
        for disp in &mut displacements {
            disp.x = 0.0;
            disp.y = 0.0;
        }

        // repulsive forces
        for i in 0..node_count {
            for j in (i + 1)..node_count {
                let delta_x = positions[i].x - positions[j].x;
                let delta_y = positions[i].y - positions[j].y;
                let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
                if distance < EPSILON {
                    distance = EPSILON;
                }

                let force = repulsive_force(k, distance);
                let displacement_x = delta_x / distance * force;
                let displacement_y = delta_y / distance * force;

                displacements[i].x += displacement_x;
                displacements[i].y += displacement_y;
                displacements[j].x -= displacement_x;
                displacements[j].y -= displacement_y;
            }
        }

        // attractive forces
        for edge in edges {
            let Some(&source_index) = index_by_id.get(edge.source.as_str()) else {
                continue;
            };
            let Some(&target_index) = index_by_id.get(edge.target.as_str()) else {
                continue;
            };

            let delta_x = positions[source_index].x - positions[target_index].x;
            let delta_y = positions[source_index].y - positions[target_index].y;
            let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
            if distance < EPSILON {
                distance = EPSILON;
            }

            let force = attractive_force(k, distance);
            let displacement_x = delta_x / distance * force;
            let displacement_y = delta_y / distance * force;

            displacements[source_index].x -= displacement_x;
            displacements[source_index].y -= displacement_y;
            displacements[target_index].x += displacement_x;
            displacements[target_index].y += displacement_y;
        }

        // update positions and clamp within canvas
        for (i, position) in positions.iter_mut().enumerate() {
            let dx = displacements[i].x;
            let dy = displacements[i].y;
            let displacement = (dx * dx + dy * dy).sqrt();

            if displacement > EPSILON {
                let limited = displacement.min(temperature);
                position.x += dx / displacement * limited;
                position.y += dy / displacement * limited;
            }

            let width = config.width_for(&nodes[i]);
            let height = config.height_for(&nodes[i]);
            let max_x = (config.canvas_width - width).max(0.0);
            let max_y = (config.canvas_height - height).max(0.0);

            position.x = position.x.clamp(0.0, max_x);
            position.y = position.y.clamp(0.0, max_y);
        }

        temperature *= COOLING_FACTOR;
        if temperature < 1.0 {
            break;
        }
    }

    let positioned_nodes = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| PositionedNode {
            id: node.id.clone(),
            x: positions[i].x,
            y: positions[i].y,
            width: config.width_for(node),
            height: config.height_for(node),
        })
        .collect();

    LayoutResult {
        nodes: positioned_nodes,
    }
}

fn repulsive_force(k: f32, distance: f32) -> f32 {
    (k * k) / distance
}

fn attractive_force(k: f32, distance: f32) -> f32 {
    (distance * distance) / k
}

fn initialize_position(index: usize, total: usize, config: &LayoutConfig) -> Point {
    use std::f32::consts::TAU;

    let total = total.max(1);
    let angle = TAU * (index as f32) / (total as f32);
    let radius = (config.canvas_width.min(config.canvas_height) / 3.0).max(10.0);
    let center_x = config.canvas_width / 2.0;
    let center_y = config.canvas_height / 2.0;

    Point {
        x: (center_x + radius * angle.cos()).clamp(0.0, config.canvas_width),
        y: (center_y + radius * angle.sin()).clamp(0.0, config.canvas_height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> LayoutConfig {
        LayoutConfig {
            canvas_width: 800.0,
            canvas_height: 600.0,
            horizontal_spacing: 0.0,
            vertical_spacing: 0.0,
            default_node_width: 50.0,
            default_node_height: 30.0,
        }
    }

    fn sample_nodes(count: usize) -> Vec<GraphNode> {
        (0..count)
            .map(|i| GraphNode {
                id: format!("node-{}", i + 1),
                width: 0.0,
                height: 0.0,
                position: None,
            })
            .collect()
    }

    #[test]
    fn empty_graph_returns_default() {
        let result = organic_layout(&[], &[], &sample_config());
        assert!(result.nodes.is_empty());
    }

    #[test]
    fn nodes_stay_within_canvas() {
        let nodes = sample_nodes(4);
        let edges = vec![GraphEdge {
            source: "node-1".into(),
            target: "node-2".into(),
        }];

        let result = organic_layout(&nodes, &edges, &sample_config());

        assert_eq!(result.nodes.len(), 4);
        for positioned in &result.nodes {
            assert!(positioned.x >= 0.0 && positioned.x <= 800.0);
            assert!(positioned.y >= 0.0 && positioned.y <= 600.0);
        }
    }

    #[test]
    fn connected_nodes_pull_together() {
        let mut nodes = sample_nodes(2);
        nodes[0].position = Some(Point { x: 0.0, y: 0.0 });
        nodes[1].position = Some(Point { x: 700.0, y: 500.0 });

        let edges = vec![GraphEdge {
            source: "node-1".into(),
            target: "node-2".into(),
        }];

        let result = organic_layout(&nodes, &edges, &sample_config());

        let distance = distance_between(&result.nodes[0], &result.nodes[1]);
        assert!(distance < 700.0);
    }

    #[test]
    fn multiple_components_remain_separate() {
        let nodes = sample_nodes(4);
        let edges = vec![
            GraphEdge {
                source: "node-1".into(),
                target: "node-2".into(),
            },
            GraphEdge {
                source: "node-3".into(),
                target: "node-4".into(),
            },
        ];

        let result = organic_layout(&nodes, &edges, &sample_config());
        assert_eq!(result.nodes.len(), 4);

        let distance_a = distance_between(&result.nodes[0], &result.nodes[1]);
        let distance_b = distance_between(&result.nodes[2], &result.nodes[3]);

        assert!(distance_a < 300.0);
        assert!(distance_b < 300.0);
    }

    fn distance_between(a: &PositionedNode, b: &PositionedNode) -> f32 {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        (dx * dx + dy * dy).sqrt()
    }
}

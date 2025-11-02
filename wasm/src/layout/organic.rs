use std::collections::HashMap;

use crate::layout::types::{
    GraphEdge, GraphNode, LayoutConfig, LayoutResult, Point, PositionedNode,
};

const MAX_ITERATIONS: usize = 300;
const INITIAL_TEMPERATURE: f32 = 120.0;
const COOLING_FACTOR: f32 = 0.95;
const EPSILON: f32 = 1e-4;
const EDGE_CROSSING_PENALTY: f32 = 0.9;
const REPULSIVE_FORCE_SCALE: f32 = 2.0;
const EDGE_LENGTH_STIFFNESS: f32 = 0.15;
const MIN_NODE_SEPARATION_PADDING: f32 = 20.0;
const OVERLAP_PENALTY_STRENGTH: f32 = 5.0;
fn node_bounds(position: &Point, width: f32, height: f32) -> (Point, Point) {
    let half_width = width * 0.5;
    let half_height = height * 0.5;

    let min_point = Point {
        x: position.x - half_width - MIN_NODE_SEPARATION_PADDING * 0.5,
        y: position.y - half_height - MIN_NODE_SEPARATION_PADDING * 0.5,
    };

    let max_point = Point {
        x: position.x + half_width + MIN_NODE_SEPARATION_PADDING * 0.5,
        y: position.y + half_height + MIN_NODE_SEPARATION_PADDING * 0.5,
    };

    (min_point, max_point)
}

fn bounding_boxes_overlap(
    position_a: &Point,
    size_a: (f32, f32),
    position_b: &Point,
    size_b: (f32, f32),
) -> bool {
    let (min_a, max_a) = node_bounds(position_a, size_a.0, size_a.1);
    let (min_b, max_b) = node_bounds(position_b, size_b.0, size_b.1);

    !(max_a.x < min_b.x || min_a.x > max_b.x || max_a.y < min_b.y || min_a.y > max_b.y)
}

fn minimum_center_distance(width_a: f32, height_a: f32, width_b: f32, height_b: f32) -> f32 {
    let half_width_sum = (width_a + width_b) * 0.5 + MIN_NODE_SEPARATION_PADDING;
    let half_height_sum = (height_a + height_b) * 0.5 + MIN_NODE_SEPARATION_PADDING;

    (half_width_sum * half_width_sum + half_height_sum * half_height_sum).sqrt()
}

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
    let mut positions: Vec<Point> = compute_initial_positions(nodes, edges, config, &index_by_id);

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

        // overlap penalties based on node dimensions
        for i in 0..node_count {
            let size_i = (config.width_for(&nodes[i]), config.height_for(&nodes[i]));

            for j in (i + 1)..node_count {
                let size_j = (config.width_for(&nodes[j]), config.height_for(&nodes[j]));

                let mut delta_x = positions[i].x - positions[j].x;
                let mut delta_y = positions[i].y - positions[j].y;
                let mut distance = (delta_x * delta_x + delta_y * delta_y).sqrt();
                let min_distance = minimum_center_distance(size_i.0, size_i.1, size_j.0, size_j.1);

                let boxes_overlap =
                    bounding_boxes_overlap(&positions[i], size_i, &positions[j], size_j);

                if !boxes_overlap && distance >= min_distance {
                    continue;
                }

                if distance < EPSILON {
                    let seed = (i as f32 + 1.0) * 12.9898 + (j as f32 + 1.0) * 78.233;
                    let angle = (seed.sin() * 43758.5453).fract() * std::f32::consts::TAU;
                    delta_x = angle.cos();
                    delta_y = angle.sin();
                    distance = 1.0;
                }

                let overlap = (min_distance - distance).max(0.0);
                let strength = OVERLAP_PENALTY_STRENGTH * (overlap / min_distance);
                let push_x = delta_x / distance * strength * overlap;
                let push_y = delta_y / distance * strength * overlap;

                displacements[i].x += push_x;
                displacements[i].y += push_y;
                displacements[j].x -= push_x;
                displacements[j].y -= push_y;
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

            let length_force = ((distance - k) / k) * EDGE_LENGTH_STIFFNESS;
            let length_adjust_x = delta_x / distance * length_force;
            let length_adjust_y = delta_y / distance * length_force;

            displacements[source_index].x -= length_adjust_x;
            displacements[source_index].y -= length_adjust_y;
            displacements[target_index].x += length_adjust_x;
            displacements[target_index].y += length_adjust_y;
        }

        // edge crossing penalties
        let crossing_pairs = detect_edge_crossings(edges, &index_by_id, &positions);
        if !crossing_pairs.is_empty() {
            for &((a_source, a_target), (b_source, b_target)) in &crossing_pairs {
                let midpoint_a = Point {
                    x: (positions[a_source].x + positions[a_target].x) * 0.5,
                    y: (positions[a_source].y + positions[a_target].y) * 0.5,
                };
                let midpoint_b = Point {
                    x: (positions[b_source].x + positions[b_target].x) * 0.5,
                    y: (positions[b_source].y + positions[b_target].y) * 0.5,
                };

                let mut diff_x = midpoint_a.x - midpoint_b.x;
                let mut diff_y = midpoint_a.y - midpoint_b.y;
                let mut distance = (diff_x * diff_x + diff_y * diff_y).sqrt();

                if distance < EPSILON {
                    let dir_a_x = positions[a_target].x - positions[a_source].x;
                    let dir_a_y = positions[a_target].y - positions[a_source].y;
                    let dir_b_x = positions[b_target].x - positions[b_source].x;
                    let dir_b_y = positions[b_target].y - positions[b_source].y;

                    let len_a = (dir_a_x * dir_a_x + dir_a_y * dir_a_y).sqrt().max(EPSILON);
                    let len_b = (dir_b_x * dir_b_x + dir_b_y * dir_b_y).sqrt().max(EPSILON);

                    let normal_a_x = -dir_a_y / len_a;
                    let normal_a_y = dir_a_x / len_a;
                    let normal_b_x = -dir_b_y / len_b;
                    let normal_b_y = dir_b_x / len_b;

                    diff_x = normal_a_x + normal_b_x;
                    diff_y = normal_a_y + normal_b_y;

                    if diff_x.abs() < EPSILON && diff_y.abs() < EPSILON {
                        diff_x = dir_a_x - dir_b_x;
                        diff_y = dir_a_y - dir_b_y;
                    }

                    distance = (diff_x * diff_x + diff_y * diff_y).sqrt().max(1.0);
                } else {
                    distance = distance.max(EPSILON);
                }

                let strength = (EDGE_CROSSING_PENALTY * k) / distance;
                let push_x = diff_x * strength;
                let push_y = diff_y * strength;

                let half_push_x = push_x * 0.5;
                let half_push_y = push_y * 0.5;

                displacements[a_source].x += half_push_x;
                displacements[a_source].y += half_push_y;
                displacements[a_target].x += half_push_x;
                displacements[a_target].y += half_push_y;

                displacements[b_source].x -= half_push_x;
                displacements[b_source].y -= half_push_y;
                displacements[b_target].x -= half_push_x;
                displacements[b_target].y -= half_push_y;
            }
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
        if temperature < 0.5 {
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
    REPULSIVE_FORCE_SCALE * (k * k) / distance
}

fn attractive_force(k: f32, distance: f32) -> f32 {
    (distance * distance) / k
}

fn compute_initial_positions(
    nodes: &[GraphNode],
    edges: &[GraphEdge],
    config: &LayoutConfig,
    index_by_id: &HashMap<&str, usize>,
) -> Vec<Point> {
    let node_count = nodes.len();
    let mut positions: Vec<Option<Point>> = nodes
        .iter()
        .map(|node| {
            node.position.map(|position| Point {
                x: position.x.clamp(0.0, config.canvas_width),
                y: position.y.clamp(0.0, config.canvas_height),
            })
        })
        .collect();

    if positions.iter().all(|position| position.is_some()) {
        return positions
            .into_iter()
            .map(|position| position.unwrap())
            .collect();
    }

    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    for edge in edges {
        let Some(&source_index) = index_by_id.get(edge.source.as_str()) else {
            continue;
        };
        let Some(&target_index) = index_by_id.get(edge.target.as_str()) else {
            continue;
        };

        adjacency[source_index].push(target_index);
        adjacency[target_index].push(source_index);
    }

    let mut visited = vec![false; node_count];
    let mut components: Vec<Vec<usize>> = Vec::new();

    for start in 0..node_count {
        if visited[start] {
            continue;
        }

        let mut stack = vec![start];
        visited[start] = true;
        let mut component = Vec::new();

        while let Some(node_index) = stack.pop() {
            component.push(node_index);

            for &neighbour in &adjacency[node_index] {
                if !visited[neighbour] {
                    visited[neighbour] = true;
                    stack.push(neighbour);
                }
            }
        }

        components.push(component);
    }

    components.sort_by(|a, b| {
        let id_a = a
            .iter()
            .map(|&idx| nodes[idx].id.as_str())
            .min()
            .unwrap_or("");
        let id_b = b
            .iter()
            .map(|&idx| nodes[idx].id.as_str())
            .min()
            .unwrap_or("");
        id_a.cmp(id_b)
    });

    let component_count = components.len().max(1);
    let mut cluster_cols = (component_count as f32).sqrt().ceil() as usize;
    if cluster_cols == 0 {
        cluster_cols = 1;
    }
    let cluster_rows = (component_count + cluster_cols - 1) / cluster_cols;

    let region_width = if cluster_cols > 0 {
        config.canvas_width / cluster_cols as f32
    } else {
        config.canvas_width
    };
    let region_height = if cluster_rows > 0 {
        config.canvas_height / cluster_rows as f32
    } else {
        config.canvas_height
    };

    for (component_index, component_nodes) in components.iter().enumerate() {
        let col = component_index % cluster_cols;
        let row = component_index / cluster_cols;

        let origin_x = region_width * col as f32;
        let origin_y = region_height * row as f32;

        let mut missing: Vec<usize> = component_nodes
            .iter()
            .copied()
            .filter(|&idx| positions[idx].is_none())
            .collect();

        if missing.is_empty() {
            continue;
        }

        missing.sort_by(|&a, &b| nodes[a].id.cmp(&nodes[b].id));

        let mut grid_cols = (missing.len() as f32).sqrt().ceil() as usize;
        if grid_cols == 0 {
            grid_cols = 1;
        }
        let mut grid_rows = (missing.len() + grid_cols - 1) / grid_cols;
        if grid_rows == 0 {
            grid_rows = 1;
        }

        let max_width = missing
            .iter()
            .map(|&idx| config.width_for(&nodes[idx]))
            .fold(0.0, f32::max);
        let max_height = missing
            .iter()
            .map(|&idx| config.height_for(&nodes[idx]))
            .fold(0.0, f32::max);

        let min_spacing_x = max_width + MIN_NODE_SEPARATION_PADDING;
        let min_spacing_y = max_height + MIN_NODE_SEPARATION_PADDING;

        let spacing_x = (region_width / (grid_cols as f32 + 1.0)).max(min_spacing_x);
        let spacing_y = (region_height / (grid_rows as f32 + 1.0)).max(min_spacing_y);

        for (i, node_index) in missing.iter().enumerate() {
            let row_index = i / grid_cols;
            let col_index = i % grid_cols;

            let mut x = origin_x + spacing_x * (col_index as f32 + 0.5);
            let mut y = origin_y + spacing_y * (row_index as f32 + 0.5);

            let width = config.width_for(&nodes[*node_index]);
            let height = config.height_for(&nodes[*node_index]);
            let max_x = (config.canvas_width - width).max(0.0);
            let max_y = (config.canvas_height - height).max(0.0);

            x = x.clamp(0.0, max_x);
            y = y.clamp(0.0, max_y);

            positions[*node_index] = Some(Point { x, y });
        }
    }

    positions
        .into_iter()
        .map(|position| {
            position.unwrap_or(Point {
                x: (config.canvas_width * 0.5).clamp(0.0, config.canvas_width),
                y: (config.canvas_height * 0.5).clamp(0.0, config.canvas_height),
            })
        })
        .collect()
}

fn detect_edge_crossings<'a>(
    edges: &'a [GraphEdge],
    index_by_id: &HashMap<&'a str, usize>,
    positions: &[Point],
) -> Vec<((usize, usize), (usize, usize))> {
    let mut crossings = Vec::new();

    for (i, edge_a) in edges.iter().enumerate() {
        let Some(&a_source) = index_by_id.get(edge_a.source.as_str()) else {
            continue;
        };
        let Some(&a_target) = index_by_id.get(edge_a.target.as_str()) else {
            continue;
        };

        for edge_b in edges.iter().skip(i + 1) {
            let Some(&b_source) = index_by_id.get(edge_b.source.as_str()) else {
                continue;
            };
            let Some(&b_target) = index_by_id.get(edge_b.target.as_str()) else {
                continue;
            };

            if shares_endpoint((a_source, a_target), (b_source, b_target)) {
                continue;
            }

            let p1 = positions[a_source];
            let p2 = positions[a_target];
            let p3 = positions[b_source];
            let p4 = positions[b_target];

            if segments_intersect(p1, p2, p3, p4) {
                crossings.push(((a_source, a_target), (b_source, b_target)));
            }
        }
    }

    crossings
}

fn shares_endpoint(edge_a: (usize, usize), edge_b: (usize, usize)) -> bool {
    edge_a.0 == edge_b.0 || edge_a.0 == edge_b.1 || edge_a.1 == edge_b.0 || edge_a.1 == edge_b.1
}

fn segments_intersect(p1: Point, p2: Point, p3: Point, p4: Point) -> bool {
    let d1 = direction(p3, p4, p1);
    let d2 = direction(p3, p4, p2);
    let d3 = direction(p1, p2, p3);
    let d4 = direction(p1, p2, p4);

    if (d1 > 0.0 && d2 < 0.0 || d1 < 0.0 && d2 > 0.0)
        && (d3 > 0.0 && d4 < 0.0 || d3 < 0.0 && d4 > 0.0)
    {
        return true;
    }

    if d1.abs() < EPSILON && on_segment(p3, p4, p1) {
        return true;
    }
    if d2.abs() < EPSILON && on_segment(p3, p4, p2) {
        return true;
    }
    if d3.abs() < EPSILON && on_segment(p1, p2, p3) {
        return true;
    }
    if d4.abs() < EPSILON && on_segment(p1, p2, p4) {
        return true;
    }

    false
}

fn direction(a: Point, b: Point, c: Point) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn on_segment(a: Point, b: Point, c: Point) -> bool {
    c.x >= a.x.min(b.x) - EPSILON
        && c.x <= a.x.max(b.x) + EPSILON
        && c.y >= a.y.min(b.y) - EPSILON
        && c.y <= a.y.max(b.y) + EPSILON
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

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

    #[test]
    fn crossing_edges_are_resolved() {
        let mut nodes = sample_nodes(4);
        nodes[0].position = Some(Point { x: 150.0, y: 150.0 });
        nodes[1].position = Some(Point { x: 450.0, y: 150.0 });
        nodes[2].position = Some(Point { x: 150.0, y: 450.0 });
        nodes[3].position = Some(Point { x: 450.0, y: 450.0 });

        let edges = vec![
            GraphEdge {
                source: "node-1".into(),
                target: "node-4".into(),
            },
            GraphEdge {
                source: "node-2".into(),
                target: "node-3".into(),
            },
        ];

        let config = sample_config();
        let result = organic_layout(&nodes, &edges, &config);

        let mut index_by_id = HashMap::new();
        let mut positions = vec![Point { x: 0.0, y: 0.0 }; result.nodes.len()];
        for (i, node) in result.nodes.iter().enumerate() {
            index_by_id.insert(node.id.as_str(), i);
            positions[i] = Point {
                x: node.x,
                y: node.y,
            };
        }

        let crossings = detect_edge_crossings(&edges, &index_by_id, &positions);
        assert!(
            crossings.is_empty(),
            "expected edge crossings to be resolved"
        );
    }

    #[test]
    fn overlapping_nodes_separate() {
        let mut nodes = sample_nodes(2);
        for node in &mut nodes {
            node.width = 180.0;
            node.height = 100.0;
        }

        nodes[0].position = Some(Point { x: 250.0, y: 250.0 });
        nodes[1].position = Some(Point { x: 255.0, y: 255.0 });

        let result = organic_layout(&nodes, &[], &sample_config());

        let center_a = Point {
            x: result.nodes[0].x,
            y: result.nodes[0].y,
        };
        let center_b = Point {
            x: result.nodes[1].x,
            y: result.nodes[1].y,
        };

        assert!(
            !bounding_boxes_overlap(
                &center_a,
                (result.nodes[0].width, result.nodes[0].height),
                &center_b,
                (result.nodes[1].width, result.nodes[1].height)
            ),
            "nodes should not overlap after layout"
        );
    }

    #[test]
    fn dense_graphs_avoid_overlap() {
        let mut nodes = sample_nodes(6);
        for (i, node) in nodes.iter_mut().enumerate() {
            node.width = 160.0;
            node.height = 90.0;
            node.position = Some(Point {
                x: 300.0 + (i as f32 * 5.0),
                y: 300.0 + (i as f32 * 5.0),
            });
        }

        let mut edges = Vec::new();
        for i in 0..nodes.len() - 1 {
            edges.push(GraphEdge {
                source: format!("node-{}", i + 1),
                target: format!("node-{}", i + 2),
            });
        }

        let result = organic_layout(&nodes, &edges, &sample_config());

        for a in 0..result.nodes.len() {
            for b in (a + 1)..result.nodes.len() {
                let center_a = Point {
                    x: result.nodes[a].x,
                    y: result.nodes[a].y,
                };
                let center_b = Point {
                    x: result.nodes[b].x,
                    y: result.nodes[b].y,
                };

                assert!(
                    !bounding_boxes_overlap(
                        &center_a,
                        (result.nodes[a].width, result.nodes[a].height),
                        &center_b,
                        (result.nodes[b].width, result.nodes[b].height)
                    ),
                    "nodes {a} and {b} overlap after layout"
                );
            }
        }
    }

    fn distance_between(a: &PositionedNode, b: &PositionedNode) -> f32 {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        (dx * dx + dy * dy).sqrt()
    }
}

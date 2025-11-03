use std::collections::{HashMap, HashSet, VecDeque};

use super::types::{GraphEdge, GraphNode, LayoutConfig, LayoutResult, PositionedNode};

// Minimum distance between nodes on circle perimeter (in radians)
const MIN_ANGULAR_SPACING: f32 = 0.3; // ~17 degrees

pub fn circular_layout(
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

    let undirected_adj = build_undirected_adjacency(nodes, edges);

    let clusters = collect_clusters(nodes, &undirected_adj);

    let canvas_cx = config.canvas_width / 2.0;
    let canvas_cy = config.canvas_height / 2.0;
    let cluster_count = clusters.len().max(1);

    let cluster_radius = calculate_cluster_radius(config, cluster_count as f32);

    let mut positioned = Vec::with_capacity(nodes.len());

    for (index, cluster) in clusters.into_iter().enumerate() {
        let cluster_angle = if cluster_count == 1 {
            0.0
        } else {
            (index as f32) * (std::f32::consts::TAU / cluster_count as f32)
        };

        let (cluster_cx, cluster_cy) = if cluster_count == 1 {
            (canvas_cx, canvas_cy)
        } else {
            let cx = canvas_cx + cluster_radius * cluster_angle.cos();
            let cy = canvas_cy + cluster_radius * cluster_angle.sin();
            (cx, cy)
        };

        let mut cluster_nodes: Vec<GraphNode> = cluster
            .into_iter()
            .filter_map(|id| node_lookup.get(&id).cloned())
            .collect();

        cluster_nodes.sort_by(|a, b| a.id.cmp(&b.id));

        let layouted = layout_cluster_nodes(cluster_nodes, (cluster_cx, cluster_cy), config);
        positioned.extend(layouted);
    }

    LayoutResult { nodes: positioned }
}

fn build_undirected_adjacency(
    nodes: &[GraphNode],
    edges: &[GraphEdge],
) -> HashMap<String, HashSet<String>> {
    let mut adjacency: HashMap<String, HashSet<String>> = nodes
        .iter()
        .map(|node| (node.id.clone(), HashSet::new()))
        .collect();

    for edge in edges {
        if let Some(left) = adjacency.get_mut(&edge.source) {
            left.insert(edge.target.clone());
        }
        if let Some(right) = adjacency.get_mut(&edge.target) {
            right.insert(edge.source.clone());
        }
    }

    adjacency
}

fn collect_clusters(
    nodes: &[GraphNode],
    adjacency: &HashMap<String, HashSet<String>>,
) -> Vec<Vec<String>> {
    let mut visited: HashSet<String> = HashSet::new();
    let mut clusters: Vec<Vec<String>> = Vec::new();

    for node in nodes {
        if visited.contains(&node.id) {
            continue;
        }

        let mut queue = VecDeque::from([node.id.clone()]);
        let mut cluster: Vec<String> = Vec::new();

        while let Some(current) = queue.pop_front() {
            if !visited.insert(current.clone()) {
                continue;
            }

            cluster.push(current.clone());

            if let Some(neighbors) = adjacency.get(&current) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        clusters.push(cluster);
    }

    clusters
}

fn layout_cluster_nodes(
    nodes: Vec<GraphNode>,
    center: (f32, f32),
    config: &LayoutConfig,
) -> Vec<PositionedNode> {
    if nodes.is_empty() {
        return Vec::new();
    }

    if nodes.len() == 1 {
        let node = &nodes[0];
        let width = config.width_for(node);
        let height = config.height_for(node);
        return vec![PositionedNode {
            id: node.id.clone(),
            x: center.0 - width / 2.0,
            y: center.1 - height / 2.0,
            width,
            height,
        }];
    }

    // Calculate optimal radius for this cluster
    let radius = calculate_cluster_radius_for_nodes(&nodes, center, config);

    // Place all nodes on a single circle perimeter with equal angular spacing
    position_nodes_on_circle(nodes, center, radius, config)
}

fn position_nodes_on_circle(
    nodes: Vec<GraphNode>,
    center: (f32, f32),
    radius: f32,
    config: &LayoutConfig,
) -> Vec<PositionedNode> {
    let count = nodes.len();
    if count == 0 {
        return Vec::new();
    }

    let mut positioned = Vec::with_capacity(count);

    // Equal angular spacing around the full circle
    let angle_step = std::f32::consts::TAU / count as f32;

    // Optional: Start at top of circle (negative Y direction) for aesthetic appeal
    let start_angle = -std::f32::consts::FRAC_PI_2; // Start at top (-90 degrees)

    for (index, node) in nodes.into_iter().enumerate() {
        let angle = start_angle + angle_step * index as f32;
        let width = config.width_for(&node);
        let height = config.height_for(&node);

        let x = center.0 + radius * angle.cos() - width / 2.0;
        let y = center.1 + radius * angle.sin() - height / 2.0;

        positioned.push(PositionedNode {
            id: node.id,
            x,
            y,
            width,
            height,
        });
    }

    positioned
}

fn calculate_cluster_radius_for_nodes(
    nodes: &[GraphNode],
    _center: (f32, f32),
    config: &LayoutConfig,
) -> f32 {
    let node_count = nodes.len();
    if node_count <= 1 {
        return 0.0;
    }

    let max_node_dimension = config.default_node_width.max(config.default_node_height);

    // Base radius grows with node count - more nodes need larger circles
    let base_radius = 80.0 + (node_count as f32 * 15.0);

    // Calculate minimum radius needed to prevent node overlap
    // For circumference distribution: circumference = node_count * (node_width + padding)
    let node_spacing = max_node_dimension * 2.0; // 100% padding between nodes
    let required_circumference = node_count as f32 * node_spacing;
    let min_radius_for_spacing = required_circumference / std::f32::consts::TAU;

    // Calculate minimum radius based on angular spacing constraints
    let min_angular_spacing = MIN_ANGULAR_SPACING;
    let actual_angular_spacing = std::f32::consts::TAU / node_count as f32;
    let spacing_factor = if actual_angular_spacing < min_angular_spacing {
        min_angular_spacing / actual_angular_spacing
    } else {
        1.0
    };
    let min_radius_for_angles = base_radius * spacing_factor;

    // Take the maximum of all requirements
    let desired_radius = base_radius
        .max(min_radius_for_spacing)
        .max(min_radius_for_angles);

    // Ensure radius fits within canvas bounds with margins on both axes
    let width_limit = (config.canvas_width / 2.0) - (config.default_node_width / 2.0) - 20.0;
    let height_limit = (config.canvas_height / 2.0) - (config.default_node_height / 2.0) - 20.0;
    let max_allowed_radius = width_limit.min(height_limit);

    desired_radius.min(max_allowed_radius).max(60.0)
}

fn calculate_cluster_radius(config: &LayoutConfig, cluster_count: f32) -> f32 {
    if cluster_count <= 1.0 {
        return 0.0;
    }

    let canvas_dimension = config.canvas_width.min(config.canvas_height);
    let max_node_dimension = config.default_node_width.max(config.default_node_height);

    // Dynamically estimate cluster radius based on expected cluster size
    // Larger canvas allows for larger individual cluster circles
    let estimated_cluster_radius = (canvas_dimension * 0.15).max(100.0); // 15% of canvas or min 100px

    // Calculate required spacing between cluster centers
    // Each cluster needs: 2 * cluster_radius + padding for non-overlap
    let inter_cluster_padding = max_node_dimension * 2.0;
    let required_spacing = estimated_cluster_radius * 2.0 + inter_cluster_padding;

    // Multiple clusters arranged in a circle around canvas center
    // Required circumference to fit all clusters with proper spacing
    let required_circumference = cluster_count * required_spacing;
    let arrangement_radius = required_circumference / std::f32::consts::TAU;

    // Ensure the arrangement fits within canvas bounds with margins
    let max_allowed_arrangement_radius =
        (canvas_dimension / 2.0) - estimated_cluster_radius - max_node_dimension - 20.0;

    // If too many clusters to fit, reduce spacing proportionally
    let final_radius = arrangement_radius.min(max_allowed_arrangement_radius);

    // Ensure minimum separation for tests and usability
    let min_separation_radius = 110.0; // Minimum radius to ensure clusters are well separated (> 150.0 distance)

    // For 2-3 clusters, use smaller radius but ensure minimum separation
    if cluster_count <= 3.0 {
        (final_radius * 0.8).max(min_separation_radius)
    } else {
        final_radius.max(min_separation_radius)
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
            width: 0.0,
            height: 0.0,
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
        let result = circular_layout(&[], &[], &base_config());
        assert!(result.nodes.is_empty());
    }

    #[test]
    fn single_node_centered() {
        let nodes = vec![make_node("n1")];
        let result = circular_layout(&nodes, &[], &base_config());
        assert_eq!(result.nodes.len(), 1);
        let placed = &result.nodes[0];
        let config = base_config();
        assert!(
            (placed.x - (config.canvas_width / 2.0 - config.default_node_width / 2.0)).abs() < 1e-3
        );
        assert!(
            (placed.y - (config.canvas_height / 2.0 - config.default_node_height / 2.0)).abs()
                < 1e-3
        );
    }

    #[test]
    fn single_cluster_even_distribution() {
        let nodes = vec![
            make_node("a"),
            make_node("b"),
            make_node("c"),
            make_node("d"),
        ];
        let edges = vec![
            make_edge("a", "b"),
            make_edge("b", "c"),
            make_edge("c", "d"),
            make_edge("d", "a"),
        ];

        let result = circular_layout(&nodes, &edges, &base_config());
        assert_eq!(result.nodes.len(), 4);

        let config = base_config();
        let cx = config.canvas_width / 2.0;
        let cy = config.canvas_height / 2.0;

        let radii: Vec<f32> = result
            .nodes
            .iter()
            .map(|n| {
                let node_cx = n.x + n.width / 2.0;
                let node_cy = n.y + n.height / 2.0;
                ((node_cx - cx).powi(2) + (node_cy - cy).powi(2)).sqrt()
            })
            .collect();

        let min_radius = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max_radius = radii.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!((max_radius - min_radius).abs() < 5.0);
    }

    #[test]
    fn multiple_clusters_are_separated() {
        let nodes = vec![
            make_node("a1"),
            make_node("a2"),
            make_node("b1"),
            make_node("b2"),
        ];
        let edges = vec![make_edge("a1", "a2")];

        let result = circular_layout(&nodes, &edges, &base_config());

        assert_eq!(result.nodes.len(), 4);

        let (mut cluster_a, mut cluster_b) = (Vec::new(), Vec::new());
        for node in result.nodes {
            if node.id.starts_with('a') {
                cluster_a.push(node);
            } else {
                cluster_b.push(node);
            }
        }

        assert_eq!(cluster_a.len(), 2);
        assert_eq!(cluster_b.len(), 2);

        let center = |nodes: &[PositionedNode]| {
            let sum_x: f32 = nodes.iter().map(|n| n.x + n.width / 2.0).sum();
            let sum_y: f32 = nodes.iter().map(|n| n.y + n.height / 2.0).sum();
            (sum_x / nodes.len() as f32, sum_y / nodes.len() as f32)
        };

        let (a_cx, a_cy) = center(&cluster_a);
        let (b_cx, b_cy) = center(&cluster_b);

        let distance = ((a_cx - b_cx).powi(2) + (a_cy - b_cy).powi(2)).sqrt();
        assert!(
            distance > 150.0,
            "Distance {:.1} should be > 150.0",
            distance
        );
    }

    #[test]
    fn ten_nodes_circular_config() {
        // Test with 10 nodes using the circular edge configuration from config/flow.ts
        let mut nodes = Vec::new();
        for i in 1..=10 {
            nodes.push(make_node(&format!("node-{}", i)));
        }

        // Edges from edgesLikeCircular configuration
        let edges = vec![
            // Inner ring triangle (nodes 1-3)
            make_edge("node-1", "node-2"),
            make_edge("node-2", "node-3"),
            make_edge("node-3", "node-1"),
            // Outer ring heptagon (nodes 4-10)
            make_edge("node-4", "node-5"),
            make_edge("node-5", "node-6"),
            make_edge("node-6", "node-7"),
            make_edge("node-7", "node-8"),
            make_edge("node-8", "node-9"),
            make_edge("node-9", "node-10"),
            make_edge("node-10", "node-4"),
            // Inner-to-outer spokes
            make_edge("node-1", "node-4"),
            make_edge("node-1", "node-7"),
            make_edge("node-2", "node-6"),
            make_edge("node-2", "node-9"),
            make_edge("node-3", "node-5"),
            make_edge("node-3", "node-8"),
        ];

        let result = circular_layout(&nodes, &edges, &base_config());
        assert_eq!(result.nodes.len(), 10);

        let config = base_config();

        // All nodes should be within canvas bounds
        for node in &result.nodes {
            assert!(node.x >= 0.0 && node.x <= config.canvas_width);
            assert!(node.y >= 0.0 && node.y <= config.canvas_height);
        }
    }

    #[test]
    fn large_cluster_single_circle() {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        for i in 0..15 {
            let id = format!("n{i}");
            nodes.push(make_node(&id));
            if i > 0 {
                edges.push(make_edge(&format!("n{}", i - 1), &id));
            }
        }

        let result = circular_layout(&nodes, &edges, &base_config());
        assert_eq!(result.nodes.len(), 15);

        let config = base_config();
        let cx = config.canvas_width / 2.0;
        let cy = config.canvas_height / 2.0;

        let radii: Vec<f32> = result
            .nodes
            .iter()
            .map(|n| {
                let ncx = n.x + n.width / 2.0;
                let ncy = n.y + n.height / 2.0;
                ((ncx - cx).powi(2) + (ncy - cy).powi(2)).sqrt()
            })
            .collect();

        // All nodes should be on the same circle (single cluster = single circle)
        let min_radius = radii.iter().copied().fold(f32::INFINITY, f32::min);
        let max_radius = radii.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        // All nodes should be approximately the same distance from center
        assert!(
            (max_radius - min_radius).abs() < 10.0,
            "Nodes should be on same circle, but radii range from {:.1} to {:.1}",
            min_radius,
            max_radius
        );

        // All nodes should be within canvas bounds
        for node in &result.nodes {
            assert!(node.x >= 0.0 && node.x <= config.canvas_width);
            assert!(node.y >= 0.0 && node.y <= config.canvas_height);
        }
    }

    #[test]
    fn equal_angular_distribution() {
        // Test that nodes are evenly distributed around the circle
        let nodes = vec![
            make_node("a"),
            make_node("b"),
            make_node("c"),
            make_node("d"),
        ];
        let edges = vec![
            make_edge("a", "b"),
            make_edge("b", "c"),
            make_edge("c", "d"),
            make_edge("d", "a"),
        ];

        let result = circular_layout(&nodes, &edges, &base_config());
        assert_eq!(result.nodes.len(), 4);

        let config = base_config();
        let cx = config.canvas_width / 2.0;
        let cy = config.canvas_height / 2.0;

        // Calculate angles from center for each node
        let mut angles: Vec<f32> = result
            .nodes
            .iter()
            .map(|n| {
                let node_cx = n.x + n.width / 2.0;
                let node_cy = n.y + n.height / 2.0;
                (node_cy - cy).atan2(node_cx - cx)
            })
            .collect();

        // Sort angles for easier comparison
        angles.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // Calculate angular differences
        let mut angular_gaps = Vec::new();
        for i in 0..angles.len() {
            let next_i = (i + 1) % angles.len();
            let mut gap = angles[next_i] - angles[i];

            // Handle wraparound case
            if gap < 0.0 {
                gap += std::f32::consts::TAU;
            }

            angular_gaps.push(gap);
        }

        // All gaps should be approximately equal (TAU / 4 = π/2 ≈ 1.57 radians)
        let expected_gap = std::f32::consts::TAU / 4.0;
        for gap in angular_gaps {
            assert!(
                (gap - expected_gap).abs() < 0.1,
                "Angular gap {:.3} should be close to expected {:.3}",
                gap,
                expected_gap
            );
        }
    }
}

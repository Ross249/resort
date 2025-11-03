use wasm_bindgen::prelude::*;

use crate::layout::{
    circular_layout, hierarchical_layout, organic_layout, orthogonal_layout, GraphEdge, GraphNode,
    LayoutConfig, LayoutResult,
};
use serde_wasm_bindgen::{from_value, to_value};

pub mod layout;

fn to_js_error(context: &str, err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&format!("{context}: {err}"))
}

/// Compute a hierarchical layout inspired by yWorks' layered algorithm showcase.
///
/// Accepts JSON-serialisable node/edge/config payloads, produces new positions for nodes.
#[wasm_bindgen]
pub fn compute_hierarchical_layout(
    nodes: JsValue,
    edges: JsValue,
    config: JsValue,
) -> Result<JsValue, JsValue> {
    let nodes: Vec<GraphNode> =
        from_value(nodes).map_err(|err| to_js_error("Invalid nodes payload", err))?;
    let edges: Vec<GraphEdge> =
        from_value(edges).map_err(|err| to_js_error("Invalid edges payload", err))?;
    let config: LayoutConfig =
        from_value(config).map_err(|err| to_js_error("Invalid layout config", err))?;

    let layout: LayoutResult = hierarchical_layout(&nodes, &edges, &config);
    to_value(&layout).map_err(|err| to_js_error("Unable to serialise layout result", err))
}

/// Compute an organic (force-directed) layout for graphs with natural clustering.
#[wasm_bindgen]
pub fn compute_organic_layout(
    nodes: JsValue,
    edges: JsValue,
    config: JsValue,
) -> Result<JsValue, JsValue> {
    let nodes: Vec<GraphNode> =
        from_value(nodes).map_err(|err| to_js_error("Invalid nodes payload", err))?;
    let edges: Vec<GraphEdge> =
        from_value(edges).map_err(|err| to_js_error("Invalid edges payload", err))?;
    let config: LayoutConfig =
        from_value(config).map_err(|err| to_js_error("Invalid layout config", err))?;

    let layout: LayoutResult = organic_layout(&nodes, &edges, &config);
    to_value(&layout).map_err(|err| to_js_error("Unable to serialise layout result", err))
}

/// Compute a circular layout that groups connected components into concentric rings.
#[wasm_bindgen]
pub fn compute_circular_layout(
    nodes: JsValue,
    edges: JsValue,
    config: JsValue,
) -> Result<JsValue, JsValue> {
    let nodes: Vec<GraphNode> =
        from_value(nodes).map_err(|err| to_js_error("Invalid nodes payload", err))?;
    let edges: Vec<GraphEdge> =
        from_value(edges).map_err(|err| to_js_error("Invalid edges payload", err))?;
    let config: LayoutConfig =
        from_value(config).map_err(|err| to_js_error("Invalid layout config", err))?;

    let layout: LayoutResult = circular_layout(&nodes, &edges, &config);
    to_value(&layout).map_err(|err| to_js_error("Unable to serialise layout result", err))
}

/// Compute an orthogonal layout that aligns nodes on a grid with compact spacing.
#[wasm_bindgen]
pub fn compute_orthogonal_layout(
    nodes: JsValue,
    edges: JsValue,
    config: JsValue,
) -> Result<JsValue, JsValue> {
    let nodes: Vec<GraphNode> =
        from_value(nodes).map_err(|err| to_js_error("Invalid nodes payload", err))?;
    let edges: Vec<GraphEdge> =
        from_value(edges).map_err(|err| to_js_error("Invalid edges payload", err))?;
    let config: LayoutConfig =
        from_value(config).map_err(|err| to_js_error("Invalid layout config", err))?;

    let layout: LayoutResult = orthogonal_layout(&nodes, &edges, &config);
    to_value(&layout).map_err(|err| to_js_error("Unable to serialise layout result", err))
}

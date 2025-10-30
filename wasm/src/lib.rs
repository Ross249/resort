use std::collections::HashMap;
use wasm_bindgen::prelude::*;

use crate::layout::{hierarchical_layout, GraphEdge, GraphNode, LayoutConfig, LayoutResult};
use serde_wasm_bindgen::{from_value, to_value};

pub mod layout;

#[wasm_bindgen]
pub fn two_sum(nums: &[i32], target: i32) -> Result<Box<[usize]>, JsValue> {
    let mut map = HashMap::new();

    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = map.get(&complement) {
            return Ok(vec![j, i].into_boxed_slice());
        }
        map.insert(num, i);
    }

    Err(JsValue::from_str("No two sum solution found"))
}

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

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn finds_indices_when_solution_exists() {
        let result = two_sum(&[2, 7, 11, 15], 9).expect("should find two indices");
        assert_eq!(&*result, &[0, 1]);
    }

    #[wasm_bindgen_test]
    fn returns_error_when_no_solution_exists() {
        let result = two_sum(&[1, 2, 3], 10);
        assert!(result.is_err());
    }
}

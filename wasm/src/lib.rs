use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn two_sum(nums: &[i32], target: i32) -> Result<Box<[usize]>, JsValue> {
    let mut map = std::collections::HashMap::new();

    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = map.get(&complement) {
            return Ok(vec![j, i].into_boxed_slice());
        }
        map.insert(num, i);
    }

    Err(JsValue::from_str("No two sum solution found"))
}

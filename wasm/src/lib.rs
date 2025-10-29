use std::collections::HashMap;
use wasm_bindgen::prelude::*;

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

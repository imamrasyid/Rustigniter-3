//! Port of `system/helpers/array_helper.php`.

use std::collections::HashMap;
use std::hash::Hash;

pub struct CiArray;

impl CiArray {
    /// Returns the value for `item` in `map`, or `default` if missing.
    pub fn element<'a, K, V>(
        item: &K,
        map: &'a HashMap<K, V>,
        default: Option<&'a V>,
    ) -> Option<&'a V>
    where
        K: Eq + Hash,
    {
        map.get(item).or(default)
    }

    /// Returns a map containing only the requested `items`, using `default` for missing keys.
    pub fn elements<'a, K, V>(
        items: &'a [K],
        map: &'a HashMap<K, V>,
        default: Option<&'a V>,
    ) -> HashMap<&'a K, Option<&'a V>>
    where
        K: Eq + Hash,
    {
        let mut result = HashMap::with_capacity(items.len());
        for item in items {
            result.insert(item, map.get(item).or(default));
        }
        result
    }

    /// Returns a map of owned keys for the requested `items`, using `default` for missing keys.
    pub fn elements_owned<K, V>(
        items: &[K],
        map: &HashMap<K, V>,
        default: Option<V>,
    ) -> HashMap<K, Option<V>>
    where
        K: Eq + Hash + Clone,
        V: Clone,
    {
        let mut out = HashMap::with_capacity(items.len());
        for item in items {
            let val = map.get(item).cloned().or_else(|| default.clone());
            out.insert(item.clone(), val);
        }
        out
    }

    /// Returns a pseudo-random element from `items` using `uuid::Uuid::new_v4()` entropy.
    pub fn random_element<T>(items: &[T]) -> Option<&T> {
        if items.is_empty() {
            return None;
        }
        let bytes = uuid::Uuid::new_v4().into_bytes();
        let idx =
            u64::from_le_bytes(bytes[..8].try_into().unwrap_or([0; 8])) as usize % items.len();
        Some(&items[idx])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_and_elements_owned_work() {
        let mut map = HashMap::new();
        map.insert("color", "red");
        map.insert("shape", "circle");

        assert_eq!(CiArray::element(&"color", &map, None), Some(&"red"));
        assert_eq!(
            CiArray::element(&"size", &map, Some(&"medium")),
            Some(&"medium")
        );

        let subset = CiArray::elements_owned(&["color", "size"], &map, Some("default"));
        assert_eq!(subset.get("color"), Some(&Some("red")));
        assert_eq!(subset.get("size"), Some(&Some("default")));
    }

    #[test]
    fn random_element_returns_item_or_none() {
        let empty: Vec<i32> = Vec::new();
        assert_eq!(CiArray::random_element(&empty), None);

        let items = vec![10, 20, 30];
        let picked = CiArray::random_element(&items).unwrap();
        assert!(items.contains(picked));
    }
}

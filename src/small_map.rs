use smallvec::SmallVec;

type Vec<T> = SmallVec<T, 4>;

#[derive(Default)]
pub struct SmallMap<K: Ord + Eq, V> {
  items: Vec<(K, V)>,
}

impl<K: Ord + Eq, V> SmallMap<K, V> {
  #[inline]
  pub fn new() -> Self {
    SmallMap { items: Vec::new() }
  }

  pub fn insert(&mut self, key: K, value: V) -> Option<V> {
    if let Some((_k, v)) = self.items.iter_mut().find(|(k, _v)| *k == key) {
      Some(std::mem::replace(v, value))
    } else {
      self.items.push((key, value));
      None
    }
  }

  // #[inline]
  pub fn get(&self, key: &K) -> Option<&V> {
    // self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    let len = self.items.len();

    if len == 4 {
      if self.items[0].0 == *key {
        Some(&self.items[0].1)
      } else if self.items[1].0 == *key {
        Some(&self.items[1].1)
      } else if self.items[2].0 == *key {
        Some(&self.items[2].1)
      } else if self.items[3].0 == *key {
        Some(&self.items[3].1)
      } else {
        None
      }
    } else if len == 3 {
      if self.items[0].0 == *key {
        Some(&self.items[0].1)
      } else if self.items[1].0 == *key {
        Some(&self.items[1].1)
      } else if self.items[2].0 == *key {
        Some(&self.items[2].1)
      } else {
        None
      }
    } else if len == 2 {
      if self.items[0].0 == *key {
        Some(&self.items[0].1)
      } else if self.items[1].0 == *key {
        Some(&self.items[1].1)
      } else {
        None
      }
    } else if len == 1 && self.items[0].0 == *key {
      Some(&self.items[0].1)
    } else if len > 4 {
      self.items[4..]
          .iter()
          .find(|(k, _)| k == key)
          .map(|(_, v)| v)
    } else {
      None
    }

    // if len > 0 && self.items[0].0 == *key {
    //   Some(&self.items[0].1)
    // } else if len > 1 && self.items[1].0 == *key {
    //   Some(&self.items[1].1)
    // } else if len > 2 && self.items[2].0 == *key {
    //   Some(&self.items[2].1)
    // } else if len > 3 && self.items[3].0 == *key {
    //   Some(&self.items[3].1)
    // } else if len > 4 {
    //   self.items[4..].iter().find(|(k, _)| k == key).map(|(_, v)| v)
    // } else {
    //   None
    // }
  }

  #[inline]
  pub fn remove(&mut self, key: &K) -> Option<V> {
    self.find_key(key).map(|idx| self.items.remove(idx).1)
  }

  // #[inline]
  pub fn contains_key(&self, key: &K) -> bool {
    // self.find_key(key).is_some()
    let len = self.items.len();

    if len == 4 {
      self.items[0].0 == *key
          || self.items[1].0 == *key
          || self.items[2].0 == *key
          || self.items[3].0 == *key
    } else if len == 3 {
      self.items[0].0 == *key || self.items[1].0 == *key || self.items[2].0 == *key
    } else if len == 2 {
      self.items[0].0 == *key || self.items[1].0 == *key
    } else if len == 1 && self.items[0].0 == *key {
      true
    } else if len > 4 {
      self.items[4..]
          .iter()
          .find(|(k, _)| k == key)
          .map(|(_, v)| v)
          .is_some()
    } else {
      false
    }
  }

  // #[inline]
  pub fn find_key(&self, key: &K) -> Option<usize> {
    let len = self.items.len();

    if len == 4 {
      if self.items[0].0 == *key {
        Some(0)
      } else if self.items[1].0 == *key {
        Some(1)
      } else if self.items[2].0 == *key {
        Some(2)
      } else if self.items[3].0 == *key {
        Some(3)
      } else {
        None
      }
    } else if len == 3 {
      if self.items[0].0 == *key {
        Some(0)
      } else if self.items[1].0 == *key {
        Some(1)
      } else if self.items[2].0 == *key {
        Some(2)
      } else {
        None
      }
    } else if len == 2 {
      if self.items[0].0 == *key {
        Some(0)
      } else if self.items[1].0 == *key {
        Some(1)
      } else {
        None
      }
    } else if len == 1 && self.items[0].0 == *key {
      Some(0)
    } else if len > 4 {
      self.items[4..].iter().position(|(k, _)| k == key)
    } else {
      None
    }

    // self.items.iter().position(|(k, _v)| key == k)
    // let len = self.items.len();
    // if len > 0 && self.items[0].0 == *key {
    //   Some(0)
    // } else if len > 1 && self.items[1].0 == *key {
    //   Some(1)
    // } else if len > 2 && self.items[2].0 == *key {
    //   Some(2)
    // } else if len > 3 && self.items[3].0 == *key {
    //   Some(3)
    // } else if len > 4 {
    //   self.items[4..].iter().position(|(k, _)| key == k)
    // } else {
    //   None
    // }
  }

  #[inline]
  pub fn len(&self) -> usize {
    self.items.len()
  }

  #[inline]
  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }

  #[inline]
  pub fn clear(&mut self) {
    self.items.clear();
  }

  #[inline]
  pub fn iter(&self) -> impl Iterator<Item = &(K, V)> {
    self.items.iter()
  }

  #[inline]
  pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut (K, V)> {
    self.items.iter_mut()
  }

  #[inline]
  pub fn keys(&self) -> impl Iterator<Item = &K> {
    self.items.iter().map(|(k, _)| k)
  }

  #[inline]
  pub fn values(&self) -> impl Iterator<Item = &V> {
    self.items.iter().map(|(_, v)| v)
  }
}

impl<K, V> std::fmt::Debug for SmallMap<K, V>
where
    K: std::fmt::Debug + Ord + Eq,
    V: std::fmt::Debug,
{
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_map()
     .entries(self.items.iter().map(|(k, v)| (k, v)))
     .finish()
  }
}

impl<K: Ord + Eq, V> IntoIterator for SmallMap<K, V> {
  type Item = (K, V);
  type IntoIter = smallvec::IntoIter<(K, V), 4>;

  fn into_iter(self) -> Self::IntoIter {
    self.items.into_iter()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_insert_and_get() {
    let mut map = SmallMap::new();

    // Insert key-value pairs
    assert_eq!(map.insert(1, "a"), None);
    assert_eq!(map.insert(2, "b"), None);

    // Get values by key
    assert_eq!(map.get(&1), Some(&"a"));
    assert_eq!(map.get(&2), Some(&"b"));
    assert_eq!(map.get(&3), None);
  }

  #[test]
  fn test_update_value() {
    let mut map = SmallMap::new();

    // Insert key-value pairs
    map.insert(1, "a");
    map.insert(2, "b");

    // Update value for an existing key
    assert_eq!(map.insert(1, "updated"), Some("a"));

    // Verify the value has been updated
    assert_eq!(map.get(&1), Some(&"updated"));
  }

  #[test]
  fn test_remove() {
    let mut map = SmallMap::new();

    // Insert key-value pairs
    map.insert(1, "a");
    map.insert(2, "b");

    // Remove a key-value pair
    assert_eq!(map.remove(&1), Some("a"));
    assert_eq!(map.get(&1), None);
    assert_eq!(map.remove(&3), None);
  }

  #[test]
  fn test_contains_key() {
    let mut map = SmallMap::new();

    // Insert key-value pairs
    map.insert(1, "a");
    map.insert(2, "b");

    // Check if keys exist
    assert!(map.contains_key(&1));
    assert!(map.contains_key(&2));
    assert!(!map.contains_key(&3));
  }

  #[test]
  fn test_len_and_is_empty() {
    let mut map = SmallMap::new();

    assert_eq!(map.len(), 0);
    assert!(map.is_empty());

    map.insert(1, "a");
    assert_eq!(map.len(), 1);
    assert!(!map.is_empty());

    map.insert(2, "b");
    assert_eq!(map.len(), 2);

    map.clear();
    assert_eq!(map.len(), 0);
    assert!(map.is_empty());
  }

  #[test]
  fn test_iter() {
    let mut map = SmallMap::new();

    map.insert(1, "a");
    map.insert(2, "b");

    let mut iter = map.iter();

    // Check iter behavior
    assert_eq!(iter.next(), Some(&(1, "a")));
    assert_eq!(iter.next(), Some(&(2, "b")));
    assert_eq!(iter.next(), None);
  }

  #[test]
  fn test_keys() {
    let mut map = SmallMap::new();

    map.insert(1, "a");
    map.insert(2, "b");

    let keys: std::vec::Vec<_> = map.keys().collect();

    assert_eq!(keys, vec![&1, &2]);
  }

  #[test]
  fn test_values() {
    let mut map = SmallMap::new();

    map.insert(1, "a");
    map.insert(2, "b");

    let values: std::vec::Vec<&&str> = map.values().collect();

    assert_eq!(values, vec![&"a", &"b"]);
  }

  #[test]
  fn test_debug() {
    let mut map = SmallMap::new();

    map.insert(1, "a");
    map.insert(2, "b");

    // Testing debug formatting
    let debug_str = format!("{:?}", map);
    println!("{}", debug_str);
    assert!(debug_str.contains("1: \"a\""));
    assert!(debug_str.contains("2: \"b\""));
  }

  #[test]
  fn test_into_iter() {
    let mut map = SmallMap::new();

    map.insert(1, "a");
    map.insert(2, "b");

    let mut iter = map.into_iter();

    // Check the items from the IntoIterator
    assert_eq!(iter.next(), Some((1, "a")));
    assert_eq!(iter.next(), Some((2, "b")));
    assert_eq!(iter.next(), None);
  }
}

use smallvec::SmallVec;

const INLINE_CAPACITY: usize = 4;

type Vec<T> = SmallVec<T, INLINE_CAPACITY>;

#[derive(Default)]
pub struct SmallSet<T: Ord + Eq> {
  items: Vec<T>,
}

impl<T: Ord + Eq> SmallSet<T> {
  pub fn new() -> Self {
    SmallSet { items: Vec::new() }
  }

  /// inserts the `value` into `self`. If the value already exists, the previous instance is returned. (This is only 
  /// meaningful for types that can be equal without being identical.)
  pub fn insert(&mut self, value: T) -> Option<T> {
    let len = self.items.len();

    if len > 0 && self.items[0] == value {
      Some(std::mem::replace(&mut self.items[0], value))
    } else if len > 1 && self.items[1] == value {
      Some(std::mem::replace(&mut self.items[1], value))
    } else if len > 2 && self.items[2] == value {
      Some(std::mem::replace(&mut self.items[2], value))
    } else if len > 3 && self.items[3] == value {
      Some(std::mem::replace(&mut self.items[3], value))
    } else if len > 4 {
      match self.items[4..].iter().position(|item| *item == value) {
        Some(idx) => {
          Some(std::mem::replace(&mut self.items[idx+4], value))
        }
        None => {
          self.items.push(value);
          None
        }
      }
    } else {
      self.items.push(value);
      None
    }
    
  }

  /// Returns `true` if `self` contains `item`; `false` otherwise. 
  #[inline]
  pub fn contains(&self, item: &T) -> bool {
    // self.find(item).is_some()
    let len = self.items.len();
    
    if len > 0 && self.items[0] == *item
        || len > 1 && self.items[1] == *item
        || len > 2 && self.items[2] == *item
        || len > 3 && self.items[3] == *item
    {
      true
    } else if len > 4 {
      self.items[4..].iter().any(|value| item == value)
    } else { 
      false
    }
  }

  /// Returns the index of `value` if found.
  #[inline]
  pub fn find(&self, value: &T) -> Option<usize> {
    // self.items.iter().position(|item| item == value)
    let len = self.items.len();
    
    if len > 0 && self.items[0] == *value {
      Some(0)
    } else if len > 1 && self.items[1] == *value {
      Some(1)
    } else if len > 2 && self.items[2] == *value {
      Some(2)
    } else if len > 3 && self.items[3] == *value {
      Some(3)
    } else if len > 4 {
      self.items[4..].iter().position(|item| item == value).map(|idx| idx + 4)
    } else { 
      None
    }
  }

  /// If `self` contains `value`, it is removed and returned.
  #[inline]
  pub fn remove(&mut self, value: &T) -> Option<T> {
    self.find(value).map(|idx| self.items.remove(idx))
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
}


impl<T: Ord + Eq> IntoIterator for SmallSet<T> {
  type Item = T;
  type IntoIter = smallvec::IntoIter<T, 4>;

  fn into_iter(self) -> Self::IntoIter {
    self.items.into_iter()
  }
}

impl<T> std::fmt::Debug for SmallSet<T>
where
    T: std::fmt::Debug + Ord + Eq,
{
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    f.debug_set().entries(self.items.iter()).finish()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_insert_and_contains() {
    let mut set = SmallSet::new();

    // Insert items
    assert_eq!(set.insert(1), None);
    assert_eq!(set.insert(2), None);

    // Check contains
    assert!(set.contains(&1));
    assert!(set.contains(&2));
    assert!(!set.contains(&3));
  }

  #[test]
  fn test_insert_duplicates() {
    let mut set = SmallSet::new();

    // Insert items
    set.insert(1);
    set.insert(2);

    // Attempt to insert duplicates
    assert_eq!(set.insert(1), Some(1));
    assert_eq!(set.insert(2), Some(2));
  }

  #[test]
  fn test_remove() {
    let mut set = SmallSet::new();

    // Insert items
    set.insert(1);
    set.insert(2);

    // Remove items
    assert_eq!(set.remove(&1), Some(1));
    assert_eq!(set.contains(&1), false);
    assert_eq!(set.remove(&3), None);
  }

  #[test]
  fn test_len_and_is_empty() {
    let mut set = SmallSet::new();

    assert_eq!(set.len(), 0);
    assert!(set.is_empty());

    set.insert(1);
    assert_eq!(set.len(), 1);
    assert!(!set.is_empty());

    set.insert(2);
    assert_eq!(set.len(), 2);

    set.clear();
    assert_eq!(set.len(), 0);
    assert!(set.is_empty());
  }

  #[test]
  fn find_values() {
    let mut set = SmallSet::new();
    set.insert(1); // idx=0
    set.insert(1); // idx=0
    set.insert(2); // idx=1
    set.insert(4); // idx=2
    set.insert(3); // idx=3
    set.insert(5); // idx=4
    set.insert(6); // idx=5
    set.insert(7); // idx=6

    assert_eq!(set.find(&1), Some(0));
    assert_eq!(set.find(&4), Some(2));
    assert_eq!(set.find(&3), Some(3));
    assert_eq!(set.find(&6), Some(5));

  }
  
  
  #[test]
  fn test_iter() {
    let mut set = SmallSet::new();

    set.insert(1);
    set.insert(2);

    let mut iter = set.into_iter();

    // Check iter behavior
    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), None);
  }

  #[test]
  fn test_debug() {
    let mut set = SmallSet::new();

    set.insert(1);
    set.insert(2);

    // Testing debug formatting
    let debug_str = format!("{:?}", set);
    assert!(debug_str.contains("1"));
    assert!(debug_str.contains("2"));
  }

  #[test]
  fn test_into_iter() {
    let mut set = SmallSet::new();

    set.insert(1);
    set.insert(2);

    let mut iter = set.into_iter();

    // Check the items from the IntoIterator
    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), None);
  }
}
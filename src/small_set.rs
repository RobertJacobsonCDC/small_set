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

  pub fn insert(&mut self, mut value: T) -> Option<T> {
    if let Some(idx) = self.find(&value) {
      std::mem::swap(&mut value, &mut self.items[idx]);
      Some(value)
    } else {
      self.items.push(value);
      None
    }
  }

  #[inline]
  pub fn contains(&self, item: &T) -> bool {
    // self.find(item).is_some()
    let len = self.items.len();
    
    if len == 4 {
      self.items[0] == *item
          || self.items[1] == *item
          || self.items[2] == *item
          || self.items[3] == *item
    } else if len == 4 {
      self.items[0] == *item
          || self.items[1] == *item
          || self.items[2] == *item
    } else if len == 2 {
      self.items[0] == *item || self.items[1] == *item
    } else if len == 1 {
      self.items[0] == *item
    } else if len > 4 {
      self.items[4..].iter().find(|&value| item == value).is_some()
    } else { 
      false 
    }
    
    // if len > 0 && self.items[0] == *item
    //     || len > 1 && self.items[1] == *item
    //     || len > 2 && self.items[2] == *item
    //     || len > 3 && self.items[3] == *item
    // {
    //   true
    // } else if len > 4 {
    //   self.items[4..].iter().find(|&value| item == value).is_some()
    // } else { 
    //   false
    // }
  }

  #[inline]
  pub fn find(&self, value: &T) -> Option<usize> {
    // self.items.iter().position(|item| item == value)
    let len = self.items.len();
    
    if len == 4 {
      if self.items[0] == *value {
        Some(0)
      } else if self.items[1] == *value {
        Some(1)
      } else if self.items[2] == *value {
        Some(2)
      } else if self.items[3] == *value {
        Some(3)
      } else { 
        None 
      }
    } else if len == 3 {
      if self.items[0] == *value {
        Some(0)
      } else if self.items[1] == *value {
        Some(1)
      } else if self.items[2] == *value {
        Some(2)
      } else {
        None
      }
    } else if len == 2 {
      if self.items[0] == *value {
        Some(0)
      } else if self.items[1] == *value {
        Some(1)
      } else {
        None
      }
    } else if len == 1 {
      if self.items[0] == *value {
        Some(0)
      } else {
        None
      }
    } else if len > 4 {
      self.items[4..].iter().position(|item| item == value)
    } else {
      None
    }
    
    // if len > 0 && self.items[0] == *value {
    //   Some(0)
    // } else if len > 1 && self.items[1] == *value {
    //   Some(1)
    // } else if len > 2 && self.items[2] == *value {
    //   Some(2)
    // } else if len > 3 && self.items[3] == *value {
    //   Some(3)
    // } else if len > 4 {
    //   self.items[4..].iter().position(|item| item == value)
    // } else { 
    //   None
    // }
  }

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
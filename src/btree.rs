use serde::{Deserialize, Serialize};

const T: usize = 2;
const MAX_KEYS: usize = 2 * T - 1;

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct BTreeMap<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    root: Option<Box<Node<K, V>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Node<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    keys: Vec<K>,
    values: Vec<V>,
    children: Vec<Box<Node<K, V>>>,
    leaf: bool,
}

impl<K, V> Default for Node<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            children: Vec::new(),
            leaf: true,
        }
    }
}

impl<K, V> BTreeMap<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.root.as_ref().and_then(|r| r.get(key))
    }

    // Insert or update a value for a key
    pub fn insert(&mut self, key: K, value: V) {
        match self.root.take() {
            None => {
                let mut root = Box::new(Node::default());
                root.keys.push(key);
                root.values.push(value);
                self.root = Some(root);
            }
            Some(mut root) => {
                if root.keys.len() == MAX_KEYS {
                    // root is full, split and create new root
                    let mut new_root = Box::new(Node {
                        keys: Vec::new(),
                        values: Vec::new(),
                        children: Vec::new(),
                        leaf: false,
                    });
                    new_root.children.push(root);
                    new_root.split_child(0);
                    new_root.insert_non_full(key, value);
                    self.root = Some(new_root);
                } else {
                    root.insert_non_full(key, value);
                    self.root = Some(root);
                }
            }
        }
    }
}

impl<K, V> Node<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    fn get(&self, key: &K) -> Option<&V> {
        // Find the index of the first key that is greater than or equal to the given key
        let mut i = 0;
        while i < self.keys.len() && key > &self.keys[i] {
            i += 1;
        }

        if i < self.keys.len() && key == &self.keys[i] {
            return Some(&self.values[i]);
        }

        if self.leaf {
            None
        } else {
            self.children[i].get(key)
        }
    }

    fn split_child(&mut self, i: usize) {
        // Split the full child into two nodes, promoting the central key
        let y = self.children[i].as_mut();

        // mid index
        let mid = y.keys.len() / 2;

        let mut z = Box::new(Node::<K, V> {
            keys: y.keys[mid + 1..].to_vec(),
            values: y.values[mid + 1..].to_vec(),
            children: Vec::new(),
            leaf: y.leaf,
        });

        let mid_key = y.keys[mid].clone();
        let mid_val = y.values[mid].clone();

        y.keys.truncate(mid);
        y.values.truncate(mid);

        if !y.leaf {
            z.children = y.children[mid + 1..].to_vec();
            y.children.truncate(mid + 1);
        }

        self.keys.insert(i, mid_key);
        self.values.insert(i, mid_val);
        self.children.insert(i + 1, z);
    }

    fn insert_non_full(&mut self, key: K, value: V) {
        let mut i = self.keys.len();
        if self.leaf {
            // Insert into leaf node
            while i > 0 && key < self.keys[i - 1] {
                i -= 1;
            }

            if i > 0 && self.keys[i - 1] == key {
                // Overwrite
                self.values[i - 1] = value;
                return;
            }

            self.keys.insert(i, key);
            self.values.insert(i, value);
        } else {
            // Internal node
            while i > 0 && key < self.keys[i - 1] {
                i -= 1;
            }

            // If the key exists at position i-1, overwrite there
            if i > 0 && self.keys[i - 1] == key {
                self.values[i - 1] = value;
                return;
            }

            if self.children[i].keys.len() == MAX_KEYS {
                self.split_child(i);
                if key > self.keys[i] {
                    i += 1;
                } else if key == self.keys[i] {
                    self.values[i] = value;
                    return;
                }
            }

            self.children[i].insert_non_full(key, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_get_single() {
        let mut bt = BTreeMap::<i32, String>::new();

        bt.insert(1, "one".to_string());

        assert_eq!(bt.get(&1), Some(&"one".to_string()));
        assert_eq!(bt.get(&2), None);
    }

    #[test]
    fn insert_overwrites_existing_key() {
        let mut bt = BTreeMap::<i32, String>::new();

        bt.insert(42, "first".to_string());
        bt.insert(42, "second".to_string());

        let v = bt.get(&42);
        assert!(v.is_some());
        assert_eq!(v.unwrap(), "second");
    }

    #[test]
    fn insert_many_causes_splits_and_all_keys_are_reachable() {
        let mut bt = BTreeMap::<i32, i32>::new();

        // Insert enough keys to cause multiple splits (T=2, MAX_KEYS=3)
        for k in 0..100 {
            bt.insert(k, k * 10);
        }

        for k in 0..100 {
            let v = bt.get(&k);
            assert!(v.is_some(), "missing key {k}");
            assert_eq!(*v.unwrap(), k * 10, "wrong value for key {k}");
        }
    }
}

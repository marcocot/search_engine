use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;

use bincode::config;

pub struct Storage<T>
where
    T: serde::Serialize + DeserializeOwned,
{
    _phantom: PhantomData<T>,
}

impl<T> Storage<T>
where
    T: Serialize + DeserializeOwned,
{
    pub fn save_index(path: &str, index: &T) -> Result<()> {
        let cfg = config::standard();

        let bytes = bincode::serde::encode_to_vec(index, cfg)?;
        std::fs::write(path, bytes)?;
        Ok(())
    }

    pub fn load_index(path: &str) -> Result<T> {
        let cfg = config::standard();
        let bytes = std::fs::read(path)?;
        let (index, _bytes_read): (T, usize) = bincode::serde::decode_from_slice(&bytes, cfg)?;
        Ok(index)
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use std::fs;

    use crate::storage::Storage;

    #[derive(Default, Serialize, Deserialize)]
    struct TestStruct {
        field1: String,
    }

    fn cleanup(path: &str) {
        let _ = fs::remove_file(path);
    }

    #[test]
    fn save_and_load_empty_index() {
        let path = "test_index_empty.bin";
        cleanup(path);

        let index = TestStruct::default();

        Storage::save_index(path, &index).expect("failed to save empty index");
        let loaded: TestStruct = Storage::load_index(path).expect("failed to load empty index");

        assert_eq!(loaded.field1, "", "field should be empty");
        cleanup(path);
    }

    #[test]
    fn save_and_load_non_empty_index() {
        let path = "test_index_non_empty.bin";
        cleanup(path);

        let mut index = TestStruct::default();
        index.field1 = "This is a test".to_owned();

        Storage::save_index(path, &index).expect("failed to save non-empty index");

        let loaded: TestStruct = Storage::load_index(path).expect("failed to load non-empty index");

        assert_eq!(loaded.field1, "This is a test", "field should match");
        cleanup(path);
    }
}

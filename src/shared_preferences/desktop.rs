use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use directories::BaseDirs;
use parking_lot::Mutex;
use serde_json::Value;

static STORE_LOCK: Mutex<()> = Mutex::new(());

pub struct DesktopSharedPreferences {
    path: PathBuf,
}

impl DesktopSharedPreferences {
    pub fn new() -> Self {
        let base = BaseDirs::new()
            .map(|d| d.data_local_dir().to_path_buf())
            .unwrap_or_else(std::env::temp_dir);
        Self {
            path: base.join("gpui-plugins").join("shared_preferences.json"),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_path(path: PathBuf) -> Self {
        Self { path }
    }

    fn read_map(&self) -> BTreeMap<String, Value> {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn write_map(&self, map: &BTreeMap<String, Value>) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn update(&self, f: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
        let _guard = STORE_LOCK.lock();
        let mut map = self.read_map();
        f(&mut map);
        self.write_map(&map)
    }

    pub fn get_string(&self, key: &str) -> Option<String> {
        let _guard = STORE_LOCK.lock();
        self.read_map()
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    pub fn set_string(&self, key: &str, value: &str) -> Result<(), String> {
        self.update(|m| {
            m.insert(key.to_owned(), Value::String(value.to_owned()));
        })
    }

    pub fn get_int(&self, key: &str) -> Option<i64> {
        let _guard = STORE_LOCK.lock();
        self.read_map().get(key).and_then(Value::as_i64)
    }

    pub fn set_int(&self, key: &str, value: i64) -> Result<(), String> {
        self.update(|m| {
            m.insert(key.to_owned(), Value::from(value));
        })
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        let _guard = STORE_LOCK.lock();
        self.read_map().get(key).and_then(Value::as_bool)
    }

    pub fn set_bool(&self, key: &str, value: bool) -> Result<(), String> {
        self.update(|m| {
            m.insert(key.to_owned(), Value::Bool(value));
        })
    }

    pub fn remove(&self, key: &str) -> Result<(), String> {
        self.update(|m| {
            m.remove(key);
        })
    }

    pub fn clear(&self) -> Result<(), String> {
        self.update(BTreeMap::clear)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        let _guard = STORE_LOCK.lock();
        self.read_map().contains_key(key)
    }
}

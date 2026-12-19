use crate::config::Config;
use crate::value::Value;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ConfigBuilder {
    data: HashMap<String, Value>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        ConfigBuilder {
            data: HashMap::new(),
        }
    }

    pub fn from_config(cfg: Config) -> Self {
        ConfigBuilder {
            data: cfg.into_map(),
        }
    }

    pub fn default(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.data
            .entry(key.to_string())
            .or_insert_with(|| value.into());
        self
    }

    pub fn set(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.data.insert(key.to_string(), value.into());
        self
    }

    pub fn env_override(mut self, env_key: &str, config_key: &str) -> Self {
        if let Ok(v) = std::env::var(env_key) {
            self.data.insert(config_key.to_string(), Value::Str(v));
        }
        self
    }

    pub fn build(self) -> Config {
        Config::from_map(self.data)
    }
}

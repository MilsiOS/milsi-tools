//! Load configuration files into a flat map of keys and values.
//!
//! The file format is chosen from the extension: `toml`, `yaml`, `yml`, `ini`
//! or `env`. Nested tables and INI sections are joined with a dot, so
//! `[server]` with `port = 80` becomes `server.port`.
//!
//! Most users should call [`Config::load`](crate::Config::load) instead of the
//! functions in this module.

use crate::duplicate::{Duplicate, DuplicatePolicy};
use crate::value::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Insert a key/value following the given duplicate policy.
fn insert(
    map: &mut HashMap<String, Value>,
    duplicates: &mut HashMap<String, Vec<String>>,
    policy: DuplicatePolicy,
    key: String,
    value: Value,
) {
    if let Some(previous) = map.get(&key) {
        duplicates
            .entry(key.clone())
            .or_insert_with(|| vec![previous.as_str().unwrap_or_default()]);
        if let Some(list) = duplicates.get_mut(&key) {
            list.push(value.as_str().unwrap_or_default());
        }
        match policy {
            DuplicatePolicy::Overwrite => {
                map.insert(key, value);
            }
            DuplicatePolicy::Ignore => {}
            DuplicatePolicy::Reject => {}
        }
        return;
    }
    map.insert(key, value);
}

fn finish(
    map: HashMap<String, Value>,
    duplicates: HashMap<String, Vec<String>>,
    policy: DuplicatePolicy,
) -> Result<HashMap<String, Value>, String> {
    if policy == DuplicatePolicy::Reject && !duplicates.is_empty() {
        let mut found: Vec<Duplicate> = duplicates
            .into_iter()
            .map(|(key, values)| Duplicate { key, values })
            .collect();
        found.sort_by(|a, b| a.key.cmp(&b.key));
        let lines: Vec<String> = found
            .iter()
            .map(|d| format!("  {}: {}", d.key, d.values.join(" -> ")))
            .collect();
        return Err(format!("duplicate config keys:\n{}", lines.join("\n")));
    }
    Ok(map)
}

/// Read a file and return its flat map of keys and values.
///
/// Repeated keys use [`DuplicatePolicy::Overwrite`]. Arrays in TOML and YAML
/// are stored as [`Value::Null`], because this crate keeps one value per key.
///
/// ```rust,no_run
/// use milsi_config::load_file;
/// use std::path::Path;
///
/// fn main() -> Result<(), String> {
///     let map = load_file(Path::new("config.toml"))?;
///     Ok(())
/// }
/// ```
pub fn load_file(path: &Path) -> Result<HashMap<String, Value>, String> {
    load_file_with_policy(path, DuplicatePolicy::default())
}

/// Read a file with a specific rule for repeated keys.
///
/// [`DuplicatePolicy::Reject`] returns an error that lists every repeated key
/// with all values seen for it.
///
/// ```rust,no_run
/// use milsi_config::{load_file_with_policy, DuplicatePolicy};
/// use std::path::Path;
///
/// fn main() -> Result<(), String> {
///     let map = load_file_with_policy(Path::new("config.env"), DuplicatePolicy::Ignore)?;
///     Ok(())
/// }
/// ```
pub fn load_file_with_policy(
    path: &Path,
    policy: DuplicatePolicy,
) -> Result<HashMap<String, Value>, String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    let content =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    match ext.as_str() {
        "toml" => load_toml(&content, policy),
        "yaml" | "yml" => load_yaml(&content, policy),
        "ini" => load_ini(&content, policy),
        "env" => load_env(&content, policy),
        _ => Err(format!("unsupported config format: '{}'", ext)),
    }
}

fn load_toml(content: &str, policy: DuplicatePolicy) -> Result<HashMap<String, Value>, String> {
    let parsed: toml::Value = toml::from_str(content).map_err(|e| format!("toml: {}", e))?;
    let mut map = HashMap::new();
    let mut duplicates = HashMap::new();
    flatten_toml("", &parsed, &mut map, &mut duplicates, policy);
    finish(map, duplicates, policy)
}

fn flatten_toml(
    prefix: &str,
    value: &toml::Value,
    out: &mut HashMap<String, Value>,
    dup: &mut HashMap<String, Vec<String>>,
    policy: DuplicatePolicy,
) {
    match value {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", prefix, k)
                };
                flatten_toml(&key, v, out, dup, policy);
            }
        }
        toml::Value::String(s) => {
            insert(out, dup, policy, prefix.to_string(), Value::Str(s.clone()));
        }
        toml::Value::Integer(i) => {
            insert(out, dup, policy, prefix.to_string(), Value::Int(*i));
        }
        toml::Value::Float(f) => {
            insert(out, dup, policy, prefix.to_string(), Value::Float(*f));
        }
        toml::Value::Boolean(b) => {
            insert(out, dup, policy, prefix.to_string(), Value::Bool(*b));
        }
        toml::Value::Datetime(d) => {
            insert(
                out,
                dup,
                policy,
                prefix.to_string(),
                Value::Str(d.to_string()),
            );
        }
        toml::Value::Array(_) => {
            insert(out, dup, policy, prefix.to_string(), Value::Null);
        }
    }
}

fn load_yaml(content: &str, policy: DuplicatePolicy) -> Result<HashMap<String, Value>, String> {
    let parsed: serde_yaml::Value =
        serde_yaml::from_str(content).map_err(|e| format!("yaml: {}", e))?;
    let mut map = HashMap::new();
    let mut duplicates = HashMap::new();
    flatten_yaml("", &parsed, &mut map, &mut duplicates, policy);
    finish(map, duplicates, policy)
}

fn flatten_yaml(
    prefix: &str,
    value: &serde_yaml::Value,
    out: &mut HashMap<String, Value>,
    dup: &mut HashMap<String, Vec<String>>,
    policy: DuplicatePolicy,
) {
    match value {
        serde_yaml::Value::Mapping(m) => {
            for (k, v) in m {
                let key_str = match k.as_str() {
                    Some(s) => s.to_string(),
                    None => match k {
                        serde_yaml::Value::Number(n) => n.to_string(),
                        serde_yaml::Value::Bool(b) => b.to_string(),
                        _ => continue,
                    },
                };
                let key = if prefix.is_empty() {
                    key_str
                } else {
                    format!("{}.{}", prefix, key_str)
                };
                flatten_yaml(&key, v, out, dup, policy);
            }
        }
        serde_yaml::Value::String(s) => {
            insert(out, dup, policy, prefix.to_string(), Value::Str(s.clone()));
        }
        serde_yaml::Value::Number(n) => {
            let v = if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(f) = n.as_f64() {
                Value::Float(f)
            } else if let Some(u) = n.as_u64() {
                Value::Int(u as i64)
            } else {
                Value::Null
            };
            insert(out, dup, policy, prefix.to_string(), v);
        }
        serde_yaml::Value::Bool(b) => {
            insert(out, dup, policy, prefix.to_string(), Value::Bool(*b));
        }
        serde_yaml::Value::Null => {
            insert(out, dup, policy, prefix.to_string(), Value::Null);
        }
        serde_yaml::Value::Sequence(_) => {
            insert(out, dup, policy, prefix.to_string(), Value::Null);
        }
        serde_yaml::Value::Tagged(t) => {
            flatten_yaml(prefix, &t.value, out, dup, policy);
        }
    }
}

fn load_ini(content: &str, policy: DuplicatePolicy) -> Result<HashMap<String, Value>, String> {
    let mut map = HashMap::new();
    let mut duplicates = HashMap::new();
    let mut section = String::new();
    for (n, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| format!("ini: invalid line {}: {}", n + 1, line))?;
        let key = if section.is_empty() {
            k.trim().to_string()
        } else {
            format!("{}.{}", section, k.trim())
        };
        insert(
            &mut map,
            &mut duplicates,
            policy,
            key,
            Value::Str(v.trim().to_string()),
        );
    }
    finish(map, duplicates, policy)
}

fn load_env(content: &str, policy: DuplicatePolicy) -> Result<HashMap<String, Value>, String> {
    let mut map = HashMap::new();
    let mut duplicates = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            if key.is_empty() {
                continue;
            }
            let val = v.trim();
            let val = val
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(val);
            insert(
                &mut map,
                &mut duplicates,
                policy,
                key,
                Value::Str(val.to_string()),
            );
        }
    }
    finish(map, duplicates, policy)
}

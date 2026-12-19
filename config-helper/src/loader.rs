use std::collections::HashMap;
use std::fs;
use std::path::Path;
use crate::value::Value;

pub fn load_file(path: &Path) -> Result<HashMap<String, Value>, String> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let content = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    match ext.as_str() {
        "toml" => load_toml(&content),
        "yaml" | "yml" => load_yaml(&content),
        "ini" => load_ini(&content),
        "env" => load_env(&content),
        _ => Err(format!("unsupported config format: '{}'", ext)),
    }
}

fn load_toml(content: &str) -> Result<HashMap<String, Value>, String> {
    let parsed: toml::Value = toml::from_str(content).map_err(|e| format!("toml: {}", e))?;
    let mut map = HashMap::new();
    flatten_toml("", &parsed, &mut map);
    Ok(map)
}

fn flatten_toml(prefix: &str, value: &toml::Value, out: &mut HashMap<String, Value>) {
    match value {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let key = if prefix.is_empty() { k.clone() } else { format!("{}.{}", prefix, k) };
                flatten_toml(&key, v, out);
            }
        }
        toml::Value::String(s) => { out.insert(prefix.to_string(), Value::Str(s.clone())); }
        toml::Value::Integer(i) => { out.insert(prefix.to_string(), Value::Int(*i)); }
        toml::Value::Float(f) => { out.insert(prefix.to_string(), Value::Float(*f)); }
        toml::Value::Boolean(b) => { out.insert(prefix.to_string(), Value::Bool(*b)); }
        toml::Value::Datetime(d) => { out.insert(prefix.to_string(), Value::Str(d.to_string())); }
        toml::Value::Array(_) => { out.insert(prefix.to_string(), Value::Null); }
    }
}

fn load_yaml(content: &str) -> Result<HashMap<String, Value>, String> {
    let parsed: serde_yaml::Value = serde_yaml::from_str(content).map_err(|e| format!("yaml: {}", e))?;
    let mut map = HashMap::new();
    flatten_yaml("", &parsed, &mut map);
    Ok(map)
}

fn flatten_yaml(prefix: &str, value: &serde_yaml::Value, out: &mut HashMap<String, Value>) {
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
                let key = if prefix.is_empty() { key_str } else { format!("{}.{}", prefix, key_str) };
                flatten_yaml(&key, v, out);
            }
        }
        serde_yaml::Value::String(s) => { out.insert(prefix.to_string(), Value::Str(s.clone())); }
        serde_yaml::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                out.insert(prefix.to_string(), Value::Int(i));
            } else if let Some(f) = n.as_f64() {
                out.insert(prefix.to_string(), Value::Float(f));
            } else if let Some(u) = n.as_u64() {
                out.insert(prefix.to_string(), Value::Int(u as i64));
            } else {
                out.insert(prefix.to_string(), Value::Null);
            }
        }
        serde_yaml::Value::Bool(b) => { out.insert(prefix.to_string(), Value::Bool(*b)); }
        serde_yaml::Value::Null => { out.insert(prefix.to_string(), Value::Null); }
        serde_yaml::Value::Sequence(_) => { out.insert(prefix.to_string(), Value::Null); }
        serde_yaml::Value::Tagged(t) => { flatten_yaml(prefix, &t.value, out); }
    }
}

fn load_ini(content: &str) -> Result<HashMap<String, Value>, String> {
    let mut map = HashMap::new();
    let mut section = String::new();
    for (n, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') { continue; }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let (k, v) = line.split_once('=').ok_or_else(|| format!("ini: invalid line {}: {}", n + 1, line))?;
        let key = if section.is_empty() { k.trim().to_string() } else { format!("{}.{}", section, k.trim()) };
        map.insert(key, Value::Str(v.trim().to_string()));
    }
    Ok(map)
}

fn load_env(content: &str) -> Result<HashMap<String, Value>, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let line = line.strip_prefix("export ").unwrap_or(line);
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            if key.is_empty() { continue; }
            let val = v.trim();
            let val = val.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                .or_else(|| val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(val);
            map.insert(key, Value::Str(val.to_string()));
        }
    }
    Ok(map)
}

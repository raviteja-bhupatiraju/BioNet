//! Schema migrations on `serde_json::Value`, run before typed deserialization.
use crate::{error::LoadError, model::Document, CURRENT_SCHEMA_VERSION};
use serde_json::{Map, Value};

/// One migration step from schema version `from` to `from + 1`.
pub struct Migration {
    /// Source schema version.
    pub from: u32,
    /// Human-readable name.
    pub name: &'static str,
    /// The transformation.
    pub apply: fn(Value) -> Result<Value, String>,
}

/// Registry of all migrations, contiguous from 0.
pub const MIGRATIONS: &[Migration] = &[Migration {
    from: 0,
    name: "v0_population_list_to_map",
    apply: migrate_v0_to_v1,
}];

fn migrate_v0_to_v1(mut v: Value) -> Result<Value, String> {
    let root = v.as_object_mut().ok_or("document is not a JSON object")?;
    let pops = root.remove("populations").ok_or("missing populations")?;
    let Value::Array(entries) = pops else {
        return Err("v0 populations must be an array".to_string());
    };
    let mut map = Map::new();
    for entry in entries {
        let Value::Object(mut obj) = entry else {
            return Err("population entry is not an object".to_string());
        };
        let id = match obj.remove("id") {
            Some(Value::String(s)) => s,
            _ => return Err("population without string id".to_string()),
        };
        if map.contains_key(&id) {
            return Err(format!("duplicate population id {id}"));
        }
        let n = obj.remove("n").ok_or_else(|| format!("population {id} missing n"))?;
        obj.insert("size".to_string(), n);
        map.insert(id, Value::Object(obj));
    }
    root.insert("populations".to_string(), Value::Object(map));
    root.insert("schema_version".to_string(), Value::from(1u32));
    Ok(v)
}

impl Document {
    /// Parses a document, migrating older schema versions first.
    pub fn from_json(s: &str) -> Result<Document, LoadError> {
        let mut v: Value = serde_json::from_str(s).map_err(|e| LoadError::Json(e.to_string()))?;
        let mut ver: u32 = match v.get("schema_version") {
            None => 0,
            Some(x) => x
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| LoadError::Json("schema_version must be a non-negative integer".to_string()))?,
        };
        if ver > CURRENT_SCHEMA_VERSION {
            return Err(LoadError::TooNew { found: ver, supported: CURRENT_SCHEMA_VERSION });
        }
        while ver < CURRENT_SCHEMA_VERSION {
            let m = MIGRATIONS
                .iter()
                .find(|m| m.from == ver)
                .ok_or(LoadError::MissingMigration { from: ver })?;
            v = (m.apply)(v).map_err(|reason| LoadError::Migration { from: ver, reason })?;
            ver += 1;
            if let Some(o) = v.as_object_mut() {
                o.insert("schema_version".to_string(), Value::from(ver));
            }
        }
        let doc: Document = serde_json::from_value(v).map_err(|e| LoadError::Json(e.to_string()))?;
        doc.check_ids().map_err(LoadError::Invalid)?;
        Ok(doc)
    }
}

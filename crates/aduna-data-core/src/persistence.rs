//! Versioned JSON persistence for ADUNA DATA CORE.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use aduna_types::{ObjectId, RelationId};
use serde::{Deserialize, Serialize};

use crate::object::DataObject;
use crate::relation::DataRelation;
use crate::{DataStore, Value};

const FORMAT_NAME: &str = "aduna-data-core";
const FORMAT_VERSION: u32 = 1;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Errors produced while saving or loading a data store.
#[derive(Debug)]
pub enum PersistenceError {
    /// An underlying filesystem operation failed.
    Io(std::io::Error),
    /// JSON serialization or deserialization failed.
    Json(serde_json::Error),
    /// The file does not belong to ADUNA DATA CORE.
    InvalidFormat,
    /// The file uses an unsupported format version.
    UnsupportedVersion(u32),
    /// An identifier is not a 32-character hexadecimal value.
    InvalidIdentifier(String),
    /// An object has an invalid revision.
    InvalidObjectRevision(String),
    /// An object identifier occurs more than once.
    DuplicateObject(String),
    /// A relation identifier occurs more than once.
    DuplicateRelation(String),
    /// A relation references an object that does not exist.
    MissingRelationEndpoint {
        /// Identifiant de la relation qui référence un objet absent.
        relation: String,

        /// Identifiant de l'objet absent.
        endpoint: String,
    },
    /// A relation kind is empty.
    InvalidRelationKind(String),
    /// The destination path has no filename.
    InvalidPath,

    /// A non-finite floating-point value cannot be represented in JSON.
    InvalidFloat,
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "filesystem error: {error}"),
            Self::Json(error) => write!(f, "JSON error: {error}"),
            Self::InvalidFormat => write!(f, "invalid ADUNA DATA CORE file format"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported persistence version: {version}")
            }
            Self::InvalidIdentifier(id) => {
                write!(f, "invalid identifier: {id}")
            }
            Self::InvalidObjectRevision(id) => {
                write!(f, "invalid revision for object: {id}")
            }
            Self::DuplicateObject(id) => {
                write!(f, "duplicate object identifier: {id}")
            }
            Self::DuplicateRelation(id) => {
                write!(f, "duplicate relation identifier: {id}")
            }
            Self::MissingRelationEndpoint { relation, endpoint } => {
                write!(
                    f,
                    "relation {relation} references missing object {endpoint}"
                )
            }
            Self::InvalidRelationKind(id) => {
                write!(f, "relation {id} has an empty kind")
            }
            Self::InvalidPath => write!(f, "destination path has no filename"),

            Self::InvalidFloat => write!(f, "non-finite floating-point values cannot be persisted"),
        }
    }
}

impl Error for PersistenceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for PersistenceError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for PersistenceError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoreSnapshot {
    format: String,
    version: u32,
    objects: Vec<ObjectSnapshot>,
    relations: Vec<RelationSnapshot>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectSnapshot {
    id: String,
    revision: u64,
    fields: BTreeMap<String, Value>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationSnapshot {
    id: String,
    source: String,
    target: String,
    kind: String,
    properties: BTreeMap<String, Value>,
}

fn parse_id(value: &str) -> Result<u128, PersistenceError> {
    if value.len() != 32 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(PersistenceError::InvalidIdentifier(value.to_owned()));
    }

    u128::from_str_radix(value, 16)
        .map_err(|_| PersistenceError::InvalidIdentifier(value.to_owned()))
}

fn save(store: &DataStore, path: &Path) -> Result<(), PersistenceError> {
    validate_store(store)?;

    let snapshot = StoreSnapshot {
        format: FORMAT_NAME.to_owned(),
        version: FORMAT_VERSION,
        objects: store
            .objects_iter()
            .map(|object| ObjectSnapshot {
                id: object.id().to_string(),
                revision: object.revision(),
                fields: object.fields().clone(),
            })
            .collect(),
        relations: store
            .relations_iter()
            .map(|relation| RelationSnapshot {
                id: relation.id().to_string(),
                source: relation.source().to_string(),
                target: relation.target().to_string(),
                kind: relation.kind().to_owned(),
                properties: relation.properties().clone(),
            })
            .collect(),
    };

    let contents = serde_json::to_vec_pretty(&snapshot)?;
    write_atomically(path, &contents)
}

fn validate_value(value: &Value) -> Result<(), PersistenceError> {
    match value {
        Value::Float(number) if !number.is_finite() => Err(PersistenceError::InvalidFloat),
        Value::Array(values) => {
            for value in values {
                validate_value(value)?;
            }
            Ok(())
        }
        Value::Map(values) => {
            for value in values.values() {
                validate_value(value)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn validate_store(store: &DataStore) -> Result<(), PersistenceError> {
    for object in store.iter_objects() {
        for value in object.fields().values() {
            validate_value(value)?;
        }
    }

    for relation in store.iter_relations() {
        for value in relation.properties().values() {
            validate_value(value)?;
        }
    }

    Ok(())
}

fn write_atomically(path: &Path, contents: &[u8]) -> Result<(), PersistenceError> {
    let filename = path.file_name().ok_or(PersistenceError::InvalidPath)?;

    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    // Create a unique temporary file in the destination directory.
    // Keeping both files in the same directory allows an atomic rename
    // on filesystems that support it.

    let (temp_path, mut file) = loop {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);

        let mut temp_name = std::ffi::OsString::from(".");
        temp_name.push(filename);
        temp_name.push(format!(".{}.{}.tmp", std::process::id(), counter));

        let temp_path = directory.join(temp_name);

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => break (temp_path, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    };

    let result = (|| -> Result<(), PersistenceError> {
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }

    result
}

fn load(path: &Path) -> Result<DataStore, PersistenceError> {
    let contents = fs::read(path)?;
    let snapshot: StoreSnapshot = serde_json::from_slice(&contents)?;

    if snapshot.format != FORMAT_NAME {
        return Err(PersistenceError::InvalidFormat);
    }

    if snapshot.version != FORMAT_VERSION {
        return Err(PersistenceError::UnsupportedVersion(snapshot.version));
    }

    // Validate all values before restoring the store.
    for object in &snapshot.objects {
        for value in object.fields.values() {
            validate_value(value)?;
        }
    }

    for relation in &snapshot.relations {
        for value in relation.properties.values() {
            validate_value(value)?;
        }
    }

    let mut store = DataStore::new();

    for object in snapshot.objects {
        let id = ObjectId::from_u128(parse_id(&object.id)?);

        let restored = DataObject::from_persisted(id, object.fields, object.revision)
            .ok_or_else(|| PersistenceError::InvalidObjectRevision(object.id.clone()))?;

        store
            .restore_object(restored)
            .map_err(|_| PersistenceError::DuplicateObject(object.id))?;
    }

    for relation in snapshot.relations {
        let relation_id = RelationId::from_u128(parse_id(&relation.id)?);
        let source = ObjectId::from_u128(parse_id(&relation.source)?);
        let target = ObjectId::from_u128(parse_id(&relation.target)?);

        if store.get_object(source).is_none() {
            return Err(PersistenceError::MissingRelationEndpoint {
                relation: relation.id,
                endpoint: relation.source,
            });
        }

        if store.get_object(target).is_none() {
            return Err(PersistenceError::MissingRelationEndpoint {
                relation: relation.id,
                endpoint: relation.target,
            });
        }

        if relation.kind.trim().is_empty() {
            return Err(PersistenceError::InvalidRelationKind(relation.id));
        }

        let restored = DataRelation::new(
            relation_id,
            source,
            target,
            relation.kind,
            relation.properties,
        );

        if !store.restore_relation(restored) {
            return Err(PersistenceError::DuplicateRelation(relation.id));
        }
    }

    Ok(store)
}

impl DataStore {
    /// Saves this store to a versioned JSON file.
    ///
    /// The file is written to a temporary file before being renamed
    /// to the destination.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization or a filesystem operation fails.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), PersistenceError> {
        save(self, path.as_ref())
    }

    /// Loads a store from a versioned JSON file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file is invalid, unsupported, or unreadable.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, PersistenceError> {
        load(path.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn test_path(name: &str) -> std::path::PathBuf {
        let counter = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);

        std::env::temp_dir().join(format!(
            "aduna-{name}-{}-{counter}.json",
            std::process::id()
        ))
    }

    #[test]
    fn saves_and_loads_objects_and_relations() {
        let path = test_path("roundtrip");
        let mut store = DataStore::new();

        let object_a = ObjectId::from_u128(1);
        let object_b = ObjectId::from_u128(2);
        let relation_id = RelationId::from_u128(10);

        let mut fields_a = BTreeMap::new();
        fields_a.insert("name".to_owned(), Value::Text("ADUNA".to_owned()));

        store.create_object(object_a, fields_a).unwrap();

        let mut fields_b = BTreeMap::new();
        fields_b.insert("name".to_owned(), Value::Text("DATA CORE".to_owned()));

        store.create_object(object_b, fields_b).unwrap();

        let mut updated_fields = BTreeMap::new();
        updated_fields.insert("name".to_owned(), Value::Text("ADUNA OS".to_owned()));

        store.update_object(object_a, updated_fields).unwrap();

        let mut properties = BTreeMap::new();
        properties.insert("weight".to_owned(), Value::Integer(5));

        store
            .create_relation(
                relation_id,
                object_a,
                object_b,
                "depends_on".to_owned(),
                properties,
            )
            .unwrap();

        store.save_to_file(&path).unwrap();

        let restored = DataStore::load_from_file(&path).unwrap();

        let restored_a = restored.get_object(object_a).unwrap();
        assert_eq!(restored_a.revision(), 2);
        assert_eq!(
            restored_a.get("name"),
            Some(&Value::Text("ADUNA OS".to_owned()))
        );

        let restored_b = restored.get_object(object_b).unwrap();
        assert_eq!(restored_b.revision(), 1);

        let restored_relation = restored.get_relation(relation_id).unwrap();
        assert_eq!(restored_relation.source(), object_a);
        assert_eq!(restored_relation.target(), object_b);
        assert_eq!(restored_relation.kind(), "depends_on");
        assert_eq!(
            restored_relation.properties().get("weight"),
            Some(&Value::Integer(5))
        );

        assert_eq!(restored.object_count(), 2);
        assert_eq!(restored.relation_count(), 1);

        let _ = fs::remove_file(path);

        assert_eq!(restored.relations_for(object_a).len(), 1);
        assert_eq!(restored.relations_for(object_b).len(), 1);

        assert!(restored.has_outgoing_relation(object_a, object_b, Some("depends_on")));

        assert!(restored.has_incoming_relation(object_a, object_b, Some("depends_on")));
    }

    #[test]
    fn rejects_invalid_json() {
        let path = test_path("invalid-json");
        fs::write(&path, b"{ invalid json").unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(result, Err(PersistenceError::Json(_))));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_an_unknown_format() {
        let path = test_path("invalid-format");

        fs::write(
            &path,
            br#"{
                "format": "another-format",
                "version": 1,
                "objects": [],
                "relations": []
            }"#,
        )
        .unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(result, Err(PersistenceError::InvalidFormat)));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_an_unsupported_version() {
        let path = test_path("invalid-version");

        fs::write(
            &path,
            br#"{
                "format": "aduna-data-core",
                "version": 999,
                "objects": [],
                "relations": []
            }"#,
        )
        .unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(
            result,
            Err(PersistenceError::UnsupportedVersion(999))
        ));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_an_invalid_object_identifier() {
        let path = test_path("invalid-id");

        fs::write(
            &path,
            br#"{
                "format": "aduna-data-core",
                "version": 1,
                "objects": [
                    {
                        "id": "invalid",
                        "revision": 1,
                        "fields": {}
                    }
                ],
                "relations": []
            }"#,
        )
        .unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(
            result,
            Err(PersistenceError::InvalidIdentifier(_))
        ));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_a_relation_with_a_missing_endpoint() {
        let path = test_path("missing-endpoint");

        fs::write(
            &path,
            br#"{
                "format": "aduna-data-core",
                "version": 1,
                "objects": [],
                "relations": [
                    {
                        "id": "0000000000000000000000000000000a",
                        "source": "00000000000000000000000000000001",
                        "target": "00000000000000000000000000000002",
                        "kind": "depends_on",
                        "properties": {}
                    }
                ]
            }"#,
        )
        .unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(
            result,
            Err(PersistenceError::MissingRelationEndpoint { .. })
        ));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_nan_when_saving() {
        let path = test_path("nan");
        let mut store = DataStore::new();

        let mut fields = BTreeMap::new();
        fields.insert("value".to_owned(), Value::Float(f64::NAN));

        store.create_object(ObjectId::from_u128(1), fields).unwrap();

        assert!(matches!(
            store.save_to_file(&path),
            Err(PersistenceError::InvalidFloat)
        ));

        assert!(!path.exists());
    }

    #[test]
    fn rejects_infinity_when_saving() {
        let path = test_path("infinity");
        let mut store = DataStore::new();

        let mut fields = BTreeMap::new();
        fields.insert("value".to_owned(), Value::Float(f64::INFINITY));

        store.create_object(ObjectId::from_u128(1), fields).unwrap();

        assert!(matches!(
            store.save_to_file(&path),
            Err(PersistenceError::InvalidFloat)
        ));

        assert!(!path.exists());
    }

    #[test]
    fn rejects_nested_non_finite_values_when_saving() {
        let path = test_path("nested-float");
        let mut store = DataStore::new();

        let mut nested = BTreeMap::new();
        nested.insert(
            "measurement".to_owned(),
            Value::Array(vec![Value::Integer(42), Value::Float(f64::NEG_INFINITY)]),
        );

        let mut fields = BTreeMap::new();
        fields.insert("metadata".to_owned(), Value::Map(nested));

        store.create_object(ObjectId::from_u128(1), fields).unwrap();

        assert!(matches!(
            store.save_to_file(&path),
            Err(PersistenceError::InvalidFloat)
        ));

        assert!(!path.exists());
    }

    #[test]
    fn failed_save_preserves_existing_file() {
        let path = test_path("preserve-existing");
        let original_contents = b"existing valid data";

        fs::write(&path, original_contents).unwrap();

        let mut store = DataStore::new();
        let mut fields = BTreeMap::new();

        fields.insert("value".to_owned(), Value::Float(f64::NAN));

        store.create_object(ObjectId::from_u128(1), fields).unwrap();

        let result = store.save_to_file(&path);

        assert!(matches!(result, Err(PersistenceError::InvalidFloat)));

        assert_eq!(fs::read(&path).unwrap(), original_contents);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_an_object_with_zero_persisted_revision() {
        let path = test_path("zero-revision");

        let json = r#"
    {
        "format": "aduna-data-core",
        "version": 1,
        "objects": [
            {
                "id": "0000000000000000000000000000002a",
                "revision": 0,
                "fields": {}
            }
        ],
        "relations": []
    }
    "#;

        fs::write(&path, json).unwrap();

        let result = DataStore::load_from_file(&path);

        assert!(matches!(
            result,
            Err(PersistenceError::InvalidObjectRevision(_))
        ));

        let _ = fs::remove_file(path);
    }
}

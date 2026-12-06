//! Port of `ICloudStandIn.swift`: iCloud played by a folder, for tests.
//!
//! A record saved is a file in the shared folder; a fetch reads the files
//! another instance wrote. The original hands records to its owner through
//! callbacks; this port returns them instead, which keeps the same data
//! flow without an owner object. The file body is the original's JSON
//! shape with the data hex-encoded, so no JSON crate is needed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct ICloudFolderEngine {
    pub folder: PathBuf,
    /// The next fetches take only records whose names start so.
    pub only: Option<String>,
    due: Vec<String>,
    /// Each record as last read or written, so a fetch hands over only
    /// what changed.
    seen: BTreeMap<String, Vec<u8>>,
}

impl ICloudFolderEngine {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        ICloudFolderEngine { folder: folder.into(), only: None, due: Vec::new(), seen: BTreeMap::new() }
    }

    fn file(&self, key: &str) -> PathBuf {
        // Windows filenames can't hold ':' (an NTFS stream separator), and
        // keys like "pin:a" do, so the key is hex-encoded in the name.
        self.folder.join(format!("{}.json", hex(key.as_bytes())))
    }

    pub fn save(&mut self, keys: &[String]) {
        for key in keys {
            if !self.due.contains(key) {
                self.due.push(key.clone());
            }
        }
    }

    pub fn delete(&mut self, keys: &[String]) {
        for key in keys {
            self.due.retain(|k| k != key);
            std::fs::remove_file(self.file(key)).ok();
            self.seen.remove(key);
        }
    }

    /// Records that changed since the last fetch: (key, data, at).
    pub fn fetch(&mut self) -> Vec<(String, Vec<u8>, u64)> {
        let mut arrived = Vec::new();
        let mut names: Vec<String> = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .filter(|n| n.ends_with(".json"))
                .collect(),
            Err(_) => return arrived,
        };
        names.sort();
        for name in names {
            let Some(stem) = name.strip_suffix(".json") else { continue };
            let Some(key_bytes) = unhex(stem) else { continue };
            let Ok(key) = String::from_utf8(key_bytes) else { continue };
            if let Some(only) = &self.only {
                if !key.starts_with(only.as_str()) {
                    continue;
                }
            }
            let Ok(raw) = std::fs::read(self.file(&key)) else { continue };
            if self.seen.get(&key) == Some(&raw) {
                continue;
            }
            let Some((data, at)) = parse_stored(&raw) else { continue };
            self.seen.insert(key.clone(), raw);
            arrived.push((key, data, at));
        }
        arrived
    }

    /// Everything due, written; the keys written, in order.
    pub fn flush(&mut self) -> Vec<String> {
        let keys = std::mem::take(&mut self.due);
        let mut written = Vec::new();
        for key in keys {
            let data = self.outgoing(&key).unwrap_or_default();
            let at = now_secs();
            let raw = format!("{{\"data\":\"{}\",\"at\":{}}}", hex(&data), at).into_bytes();
            std::fs::create_dir_all(&self.folder).ok();
            if std::fs::write(self.file(&key), &raw).is_err() {
                continue;
            }
            self.seen.insert(key.clone(), raw);
            written.push(key);
        }
        written
    }

    /// Stands in for the owner's outgoing record: the last thing saved for
    /// a key. The original asks its owner; here the caller can override.
    pub fn outgoing(&self, key: &str) -> Option<Vec<u8>> {
        self.seen.get(key).cloned().map(|raw| parse_stored(&raw).map(|(d, _)| d).unwrap_or_default())
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

fn parse_stored(raw: &[u8]) -> Option<(Vec<u8>, u64)> {
    let text = std::str::from_utf8(raw).ok()?;
    let data_at = text.find("\"data\":\"")? + 8;
    let data_end = text[data_at..].find('"')? + data_at;
    let data = unhex(&text[data_at..data_end])?;
    let at_at = text.find("\"at\":")? + 5;
    let at: u64 = text[at_at..].trim_end_matches('}').trim().parse().ok()?;
    Some((data, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("search-rs-icloud-{}-{}", tag, std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        dir
    }

    #[test]
    fn saved_records_come_back_from_another_engine() {
        let dir = temp_folder("roundtrip");
        let mut one = ICloudFolderEngine::new(&dir);
        one.save(&["pin:a".to_string()]);
        assert_eq!(one.flush(), vec!["pin:a".to_string()]);

        let mut two = ICloudFolderEngine::new(&dir);
        let arrived = two.fetch();
        assert_eq!(arrived.len(), 1);
        assert_eq!(arrived[0].0, "pin:a");
        // Nothing changed since: a second fetch hands over nothing.
        assert!(two.fetch().is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn only_takes_matching_prefixes() {
        let dir = temp_folder("only");
        let mut one = ICloudFolderEngine::new(&dir);
        one.save(&["pin:a".to_string(), "row:b".to_string()]);
        one.flush();

        let mut two = ICloudFolderEngine::new(&dir);
        two.only = Some("row:".into());
        let arrived = two.fetch();
        assert_eq!(arrived.len(), 1);
        assert_eq!(arrived[0].0, "row:b");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn deleted_records_are_gone() {
        let dir = temp_folder("delete");
        let mut engine = ICloudFolderEngine::new(&dir);
        engine.save(&["pin:a".to_string()]);
        engine.flush();
        engine.delete(&["pin:a".to_string()]);
        assert!(!engine.file("pin:a").exists());
        assert!(engine.fetch().is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hex_roundtrips() {
        let data = vec![0u8, 1, 255, 16];
        assert_eq!(unhex(&hex(&data)), Some(data));
        assert_eq!(unhex("abc"), None);
    }
}

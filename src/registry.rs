use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceInfo {
    pub pid: u32,
    pub socket_path: PathBuf,
    pub name: Option<String>,
}

pub fn instances_dir() -> PathBuf {
    let cache_root = env::var_os("XDG_CACHE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join(".cache"))
        })
        .unwrap_or_else(env::temp_dir);
    cache_root.join("hx-remote").join("instances")
}

pub fn register_instance(info: &InstanceInfo) -> std::io::Result<()> {
    let dir = instances_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.json", info.pid));
    let json = serde_json::to_string(info)?;
    fs::write(path, json)
}

pub fn unregister_instance(pid: u32) {
    let _ = fs::remove_file(instances_dir().join(format!("{}.json", pid)));
}

pub fn get_active_instances() -> Vec<InstanceInfo> {
    let dir = instances_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };

    let mut instances = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "json")
            && let Ok(contents) = fs::read_to_string(&path)
        {
            if let Ok(info) = serde_json::from_str::<InstanceInfo>(&contents) {
                // Check if socket is actually listening
                if crate::client::socket_is_listening(&info.socket_path).unwrap_or(false) {
                    instances.push(info);
                } else {
                    let _ = fs::remove_file(&path);
                }
            } else {
                let _ = fs::remove_file(&path);
            }
        }
    }

    // Sort by pid so that index is stable
    instances.sort_by_key(|info| info.pid);
    instances
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS mkinitcpio-conf - mkinitcpio configuration management.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Compression {
    Gzip,
    Bzip2,
    Xz,
    Lzma,
    Lzop,
    Zstd,
    None,
}

impl Compression {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Gzip => "gzip",
            Self::Bzip2 => "bzip2",
            Self::Xz => "xz",
            Self::Lzma => "lzma",
            Self::Lzop => "lzop",
            Self::Zstd => "zstd",
            Self::None => "cat",
        }
    }
}

impl std::str::FromStr for Compression {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "gzip" => Ok(Self::Gzip),
            "bzip2" => Ok(Self::Bzip2),
            "xz" => Ok(Self::Xz),
            "lzma" => Ok(Self::Lzma),
            "lzop" => Ok(Self::Lzop),
            "zstd" => Ok(Self::Zstd),
            "cat" => Ok(Self::None),
            _ => Err(format!("invalid compression: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MkinitcpioError {
    EmptyHook,
    EmptyPreset,
    DuplicateHook(String),
    HookNotFound(String),
    InvalidCompression(String),
}

impl fmt::Display for MkinitcpioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHook => write!(f, "hook name must not be empty"),
            Self::EmptyPreset => write!(f, "preset name must not be empty"),
            Self::DuplicateHook(h) => write!(f, "duplicate hook: {h}"),
            Self::HookNotFound(h) => write!(f, "hook not found: {h}"),
            Self::InvalidCompression(c) => write!(f, "invalid compression: {c}"),
        }
    }
}

impl std::error::Error for MkinitcpioError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hook {
    pub name: String,
    pub stage: String,
    pub modules: Vec<String>,
}

impl Hook {
    pub fn new(name: impl Into<String>, stage: impl Into<String>) -> Result<Self, MkinitcpioError> {
        let name = name.into();
        if name.is_empty() {
            return Err(MkinitcpioError::EmptyHook);
        }
        Ok(Self {
            name,
            stage: stage.into(),
            modules: vec![],
        })
    }

    pub fn add_module(&mut self, module: impl Into<String>) {
        self.modules.push(module.into());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub hooks: Vec<String>,
    pub compression: Compression,
    pub binary: String,
}

impl Preset {
    pub fn new(name: impl Into<String>) -> Result<Self, MkinitcpioError> {
        let name = name.into();
        if name.is_empty() {
            return Err(MkinitcpioError::EmptyPreset);
        }
        Ok(Self {
            name,
            hooks: vec![],
            compression: Compression::Zstd,
            binary: "/usr/bin/mkinitcpio".into(),
        })
    }

    pub fn with_compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    pub fn add_hook(mut self, hook: impl Into<String>) -> Self {
        self.hooks.push(hook.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MkinitcpioConfig {
    pub hooks: BTreeMap<String, Hook>,
    pub presets: BTreeMap<String, Preset>,
    pub default_preset: String,
    pub modules: Vec<String>,
}

impl MkinitcpioConfig {
    pub fn new() -> Self {
        let mut config = Self {
            hooks: BTreeMap::new(),
            presets: BTreeMap::new(),
            default_preset: "default".to_string(),
            modules: vec![
                "base".into(),
                "udev".into(),
                "autodetect".into(),
                "modconf".into(),
                "block".into(),
                "filesystems".into(),
                "keyboard".into(),
                "keymap".into(),
                "consolefont".into(),
            ],
        };
        config.add_default_hooks();
        config
    }

    fn add_default_hooks(&mut self) {
        self.hooks
            .insert("base".into(), Hook::new("base", "early").unwrap());
        self.hooks
            .insert("udev".into(), Hook::new("udev", "early").unwrap());
        self.hooks.insert(
            "autodetect".into(),
            Hook::new("autodetect", "early").unwrap(),
        );
        self.hooks
            .insert("modconf".into(), Hook::new("modconf", "install").unwrap());
        self.hooks
            .insert("block".into(), Hook::new("block", "early").unwrap());
        self.hooks.insert(
            "filesystems".into(),
            Hook::new("filesystems", "early").unwrap(),
        );
        self.hooks
            .insert("keyboard".into(), Hook::new("keyboard", "early").unwrap());
        self.hooks
            .insert("keymap".into(), Hook::new("keymap", "early").unwrap());
        self.hooks.insert(
            "consolefont".into(),
            Hook::new("consolefont", "early").unwrap(),
        );
    }

    pub fn add_hook(&mut self, hook: Hook) -> Result<(), MkinitcpioError> {
        if self.hooks.contains_key(&hook.name) {
            return Err(MkinitcpioError::DuplicateHook(hook.name));
        }
        self.hooks.insert(hook.name.clone(), hook);
        Ok(())
    }

    pub fn remove_hook(&mut self, name: &str) -> Result<Hook, MkinitcpioError> {
        self.hooks
            .remove(name)
            .ok_or_else(|| MkinitcpioError::HookNotFound(name.to_string()))
    }

    pub fn add_preset(&mut self, preset: Preset) -> Result<(), MkinitcpioError> {
        self.presets.insert(preset.name.clone(), preset);
        Ok(())
    }

    pub fn set_default_preset(&mut self, preset: &str) -> Result<(), MkinitcpioError> {
        if !self.presets.contains_key(preset) {
            return Err(MkinitcpioError::HookNotFound(preset.to_string()));
        }
        self.default_preset = preset.to_string();
        Ok(())
    }

    pub fn render_preset(&self, preset_name: &str) -> Result<String, MkinitcpioError> {
        let preset = self
            .presets
            .get(preset_name)
            .ok_or_else(|| MkinitcpioError::HookNotFound(preset_name.to_string()))?;

        let mut out = String::new();
        out.push_str(&format!("PRESETS=(\"{}\")\n", preset_name));
        out.push_str(&format!("HOOKS=({})\n", preset.hooks.join(" ")));
        out.push_str(&format!(
            "COMPRESSION=\"{}\"\n",
            preset.compression.as_str()
        ));
        out.push_str(&format!(
            "/usr/bin/mkinitcpio -p \"$PRESETS\" -c /etc/mkinitcpio.conf -d /boot/{}",
            preset_name
        ));
        Ok(out)
    }

    pub fn render_hooks(&self) -> String {
        let mut out = String::new();
        for (name, hook) in &self.hooks {
            out.push_str(&format!(
                "HOOK_{}=\"{}\"\n",
                name.to_uppercase(),
                hook.modules.join(" ")
            ));
        }
        out
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_MKINITCPIO_CONF_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/mkinitcpio-conf.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // initramfs hook config must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for MkinitcpioConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_create_config() {
        let cfg = MkinitcpioConfig::new();
        assert_eq!(cfg.hooks.len(), 9);
        assert_eq!(cfg.modules.len(), 9);
    }

    #[test]
    fn test_add_hook() {
        let mut cfg = MkinitcpioConfig::new();
        let hook = Hook::new("custom", "install").unwrap();
        cfg.add_hook(hook).unwrap();
        assert_eq!(cfg.hooks.len(), 10);
    }

    #[test]
    fn test_duplicate_hook_rejected() {
        let mut cfg = MkinitcpioConfig::new();
        let hook = Hook::new("base", "early").unwrap();
        assert!(cfg.add_hook(hook).is_err());
    }

    #[test]
    fn test_add_preset() {
        let mut cfg = MkinitcpioConfig::new();
        let preset = Preset::new("custom")
            .unwrap()
            .with_compression(Compression::Gzip);
        cfg.add_preset(preset).unwrap();
        assert_eq!(cfg.presets.len(), 1);
    }

    #[test]
    fn test_render_preset() {
        let mut cfg = MkinitcpioConfig::new();
        let preset = Preset::new("default")
            .unwrap()
            .with_compression(Compression::Zstd)
            .add_hook("base")
            .add_hook("udev");
        cfg.add_preset(preset).unwrap();
        let rendered = cfg.render_preset("default").unwrap();
        assert!(rendered.contains("PRESETS=(\"default\")"));
        assert!(rendered.contains("COMPRESSION=\"zstd\""));
    }

    #[test]
    fn test_compression_from_str() {
        assert_eq!(Compression::from_str("gzip"), Ok(Compression::Gzip));
        assert_eq!(Compression::from_str("zstd"), Ok(Compression::Zstd));
        assert!(Compression::from_str("invalid").is_err());
    }

    #[test]
    fn test_persistence() {
        let mut cfg = MkinitcpioConfig::new();
        let preset = Preset::new("test").unwrap();
        cfg.add_preset(preset).unwrap();
        let path = PathBuf::from("/tmp/test-mkinitcpio-conf.json");
        cfg.save_to(&path).unwrap();
        let cfg2 = MkinitcpioConfig::load_from(&path).unwrap();
        assert_eq!(cfg2.presets.len(), 1);
        std::fs::remove_file(path).ok();
    }
}

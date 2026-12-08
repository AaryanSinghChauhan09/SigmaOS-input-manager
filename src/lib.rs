//! SigmaOS input manager for keyboard, mouse, and touchpad configuration.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in input management.
#[derive(Debug, Error)]
pub enum InputError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Input device not found: {0}")]
    DeviceNotFound(String),
    #[error("Invalid input device: {0}")]
    InvalidDevice(String),
}

/// Input device types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InputDeviceType {
    Keyboard,
    Mouse,
    Touchpad,
    Trackpoint,
    Tablet,
}

/// Input device status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InputDeviceStatus {
    Active,
    Inactive,
    Disabled,
}

/// Input device configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputDevice {
    pub id: String,
    pub name: String,
    pub device_type: InputDeviceType,
    pub status: InputDeviceStatus,
    pub driver: String,
    pub vendor_id: Option<String>,
    pub product_id: Option<String>,
    pub settings: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl InputDevice {
    /// Creates a new input device.
    pub fn new(name: String, device_type: InputDeviceType) -> Self {
        let now = Utc::now();
        Self {
            id: format!("dev-{}", now.timestamp()),
            name,
            device_type,
            status: InputDeviceStatus::Active,
            driver: "default".to_string(),
            vendor_id: None,
            product_id: None,
            settings: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets a driver for the device.
    pub fn set_driver(&mut self, driver: String) {
        self.driver = driver;
        self.updated_at = Utc::now();
    }

    /// Sets vendor ID.
    pub fn set_vendor_id(&mut self, vendor_id: String) {
        self.vendor_id = Some(vendor_id);
        self.updated_at = Utc::now();
    }

    /// Sets product ID.
    pub fn set_product_id(&mut self, product_id: String) {
        self.product_id = Some(product_id);
        self.updated_at = Utc::now();
    }

    /// Sets a device setting.
    pub fn set_setting(&mut self, key: String, value: String) {
        self.settings.insert(key, value);
        self.updated_at = Utc::now();
    }

    /// Gets a device setting.
    pub fn get_setting(&self, key: &str) -> Option<&str> {
        self.settings.get(key).map(|s| s.as_str())
    }

    /// Changes device status.
    pub fn set_status(&mut self, status: InputDeviceStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Checks if device is active.
    pub fn is_active(&self) -> bool {
        self.status == InputDeviceStatus::Active
    }

    /// Checks if device is disabled.
    pub fn is_disabled(&self) -> bool {
        self.status == InputDeviceStatus::Disabled
    }
}

/// Input manager state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputManagerState {
    pub devices: HashMap<String, InputDevice>,
    pub default_keyboard: Option<String>,
    pub default_mouse: Option<String>,
    pub default_touchpad: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl InputManagerState {
    /// Creates a new input manager state.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            devices: HashMap::new(),
            default_keyboard: None,
            default_mouse: None,
            default_touchpad: None,
            created_at: now,
            updated_at: now,
        }
    }
}

impl Default for InputManagerState {
    fn default() -> Self {
        Self::new()
    }
}

/// Input manager for device management.
pub struct InputManager {
    pub state: InputManagerState,
    pub state_path: PathBuf,
}

impl InputManager {
    /// Creates a new input manager.
    pub fn new(state_path: PathBuf) -> Result<Self, InputError> {
        let state = if state_path.exists() {
            let content = fs::read_to_string(&state_path)?;
            serde_json::from_str(&content)?
        } else {
            InputManagerState::new()
        };

        Ok(Self { state, state_path })
    }

    /// Saves the current state.
    pub fn save(&self) -> Result<(), InputError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.state)?;
        fs::write(&self.state_path, json)?;
        Ok(())
    }

    /// Adds a new input device.
    pub fn add_device(&mut self, device: InputDevice) -> Result<(), InputError> {
        self.state.devices.insert(device.id.clone(), device);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Removes an input device.
    pub fn remove_device(&mut self, device_id: &str) -> Result<bool, InputError> {
        let removed = self.state.devices.remove(device_id).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets an input device by ID.
    pub fn get_device(&self, device_id: &str) -> Option<&InputDevice> {
        self.state.devices.get(device_id)
    }

    /// Gets a mutable input device by ID.
    pub fn get_device_mut(&mut self, device_id: &str) -> Option<&mut InputDevice> {
        self.state.devices.get_mut(device_id)
    }

    /// Lists all input devices.
    pub fn list_devices(&self) -> Vec<&InputDevice> {
        self.state.devices.values().collect()
    }

    /// Lists devices by type.
    pub fn list_devices_by_type(&self, device_type: &InputDeviceType) -> Vec<&InputDevice> {
        self.state
            .devices
            .values()
            .filter(|d| &d.device_type == device_type)
            .collect()
    }

    /// Sets default keyboard.
    pub fn set_default_keyboard(&mut self, device_id: String) -> Result<(), InputError> {
        if !self.state.devices.contains_key(&device_id) {
            return Err(InputError::DeviceNotFound(device_id));
        }
        self.state.default_keyboard = Some(device_id);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Sets default mouse.
    pub fn set_default_mouse(&mut self, device_id: String) -> Result<(), InputError> {
        if !self.state.devices.contains_key(&device_id) {
            return Err(InputError::DeviceNotFound(device_id));
        }
        self.state.default_mouse = Some(device_id);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Sets default touchpad.
    pub fn set_default_touchpad(&mut self, device_id: String) -> Result<(), InputError> {
        if !self.state.devices.contains_key(&device_id) {
            return Err(InputError::DeviceNotFound(device_id));
        }
        self.state.default_touchpad = Some(device_id);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Gets default keyboard.
    pub fn get_default_keyboard(&self) -> Option<&InputDevice> {
        self.state
            .default_keyboard
            .as_ref()
            .and_then(|id| self.state.devices.get(id))
    }

    /// Gets default mouse.
    pub fn get_default_mouse(&self) -> Option<&InputDevice> {
        self.state
            .default_mouse
            .as_ref()
            .and_then(|id| self.state.devices.get(id))
    }

    /// Gets default touchpad.
    pub fn get_default_touchpad(&self) -> Option<&InputDevice> {
        self.state
            .default_touchpad
            .as_ref()
            .and_then(|id| self.state.devices.get(id))
    }

    /// Enables a device.
    pub fn enable_device(&mut self, device_id: &str) -> Result<(), InputError> {
        if let Some(device) = self.state.devices.get_mut(device_id) {
            device.set_status(InputDeviceStatus::Active);
            self.state.updated_at = Utc::now();
            Ok(())
        } else {
            Err(InputError::DeviceNotFound(device_id.to_string()))
        }
    }

    /// Disables a device.
    pub fn disable_device(&mut self, device_id: &str) -> Result<(), InputError> {
        if let Some(device) = self.state.devices.get_mut(device_id) {
            device.set_status(InputDeviceStatus::Disabled);
            self.state.updated_at = Utc::now();
            Ok(())
        } else {
            Err(InputError::DeviceNotFound(device_id.to_string()))
        }
    }

    /// Detects input devices by parsing `/proc/bus/input/devices`.
    /// Returns an empty list when the file is absent or unreadable.
    pub fn detect_devices(&mut self) -> Result<Vec<InputDevice>, InputError> {
        let text = match std::fs::read_to_string("/proc/bus/input/devices") {
            Ok(t) => t,
            Err(_) => return Ok(Vec::new()),
        };
        let mut devices = Vec::new();
        let mut name = String::new();
        let mut handlers = String::new();
        let mut has_rel = false;
        let mut has_key = false;
        let mut has_abs = false;

        let flush = |name: &mut String,
                     handlers: &mut String,
                     has_rel: &mut bool,
                     has_key: &mut bool,
                     has_abs: &mut bool,
                     devices: &mut Vec<InputDevice>| {
            if name.is_empty() {
                return;
            }
            let lower = name.to_lowercase();
            let device_type = if lower.contains("touchpad") {
                Some(InputDeviceType::Touchpad)
            } else if lower.contains("trackpoint") || lower.contains("track point") {
                Some(InputDeviceType::Trackpoint)
            } else if lower.contains("tablet") || lower.contains("pen") {
                Some(InputDeviceType::Tablet)
            } else if handlers.split_whitespace().any(|h| h == "kbd")
                || lower.contains("keyboard")
                || (*has_key && !*has_rel)
            {
                Some(InputDeviceType::Keyboard)
            } else if *has_rel || lower.contains("mouse") || lower.contains("pointer") {
                Some(InputDeviceType::Mouse)
            } else if *has_abs && (lower.contains("touch") || lower.contains("wacom")) {
                Some(InputDeviceType::Touchpad)
            } else {
                None
            };
            if let Some(t) = device_type {
                devices.push(InputDevice::new(std::mem::take(name), t));
            } else {
                name.clear();
            }
            handlers.clear();
            *has_rel = false;
            *has_key = false;
            *has_abs = false;
        };

        for line in text.lines() {
            if line.is_empty() {
                flush(
                    &mut name,
                    &mut handlers,
                    &mut has_rel,
                    &mut has_key,
                    &mut has_abs,
                    &mut devices,
                );
                continue;
            }
            if let Some(rest) = line.strip_prefix("N: Name=\"") {
                name = rest.trim_end_matches('"').to_string();
            } else if let Some(rest) = line.strip_prefix("H: Handlers=") {
                handlers = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("B: REL=") {
                has_rel = rest.trim() != "0";
            } else if let Some(rest) = line.strip_prefix("B: KEY=") {
                has_key = rest.trim() != "0";
            } else if let Some(rest) = line.strip_prefix("B: ABS=") {
                has_abs = rest.trim() != "0";
            }
        }
        flush(
            &mut name,
            &mut handlers,
            &mut has_rel,
            &mut has_key,
            &mut has_abs,
            &mut devices,
        );
        Ok(devices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_input_device_creation() {
        let device = InputDevice::new("Test Keyboard".to_string(), InputDeviceType::Keyboard);
        assert_eq!(device.name, "Test Keyboard");
        assert_eq!(device.device_type, InputDeviceType::Keyboard);
        assert!(device.is_active());
        assert!(!device.is_disabled());
    }

    #[test]
    fn test_input_device_settings() {
        let mut device = InputDevice::new("Test Mouse".to_string(), InputDeviceType::Mouse);
        device.set_setting("dpi".to_string(), "1600".to_string());
        assert_eq!(device.get_setting("dpi"), Some("1600"));
    }

    #[test]
    fn test_input_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let manager = InputManager::new(state_path).unwrap();
        assert_eq!(manager.state.devices.len(), 0);
    }

    #[test]
    fn test_add_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let mut manager = InputManager::new(state_path).unwrap();

        let device = InputDevice::new("Test Device".to_string(), InputDeviceType::Keyboard);
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        assert_eq!(manager.state.devices.len(), 1);
        assert!(manager.get_device(&device_id).is_some());
    }

    #[test]
    fn test_remove_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let mut manager = InputManager::new(state_path).unwrap();

        let device = InputDevice::new("Test Device".to_string(), InputDeviceType::Mouse);
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();
        assert_eq!(manager.state.devices.len(), 1);

        let removed = manager.remove_device(&device_id).unwrap();
        assert!(removed);
        assert_eq!(manager.state.devices.len(), 0);
    }

    #[test]
    fn test_set_default_keyboard() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let mut manager = InputManager::new(state_path).unwrap();

        let device = InputDevice::new("Test Keyboard".to_string(), InputDeviceType::Keyboard);
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        manager.set_default_keyboard(device_id.clone()).unwrap();
        assert_eq!(manager.state.default_keyboard, Some(device_id));
    }

    #[test]
    fn test_enable_disable_device() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let mut manager = InputManager::new(state_path).unwrap();

        let device = InputDevice::new("Test Device".to_string(), InputDeviceType::Mouse);
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        manager.disable_device(&device_id).unwrap();
        assert!(manager.get_device(&device_id).unwrap().is_disabled());

        manager.enable_device(&device_id).unwrap();
        assert!(manager.get_device(&device_id).unwrap().is_active());
    }

    #[test]
    fn test_detect_devices() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("input.json");
        let mut manager = InputManager::new(state_path).unwrap();

        let devices = manager.detect_devices().unwrap();
        assert!(devices.iter().all(|d| !d.name.is_empty()));
    }
}

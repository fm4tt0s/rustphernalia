//! FIT file device information extractor
//! 
//! This module provides functionality to parse FIT (Flexible and Interoperable
//! Data Transfer) files and extract device/sensor information.

use anyhow::{Context, Result};
use fitparser::{profile::MesgNum, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Represents a single device/sensor from a FIT file
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub product_name: Option<String>,
    pub serial_number: Option<String>,
    pub software_version: Option<String>,
    pub hardware_version: Option<String>,
    pub battery_status: Option<String>,
    pub battery_voltage: Option<String>,
    pub device_index: Option<u8>,
    pub device_type: Option<String>,
    pub ant_device_number: Option<u16>,
    pub ant_transmission_type: Option<u8>,
    pub ant_network: Option<String>,
    /// All raw fields for this device (for detailed view)
    pub raw_fields: HashMap<String, String>,
}

/// Key used for deduplicating devices
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct DeviceKey {
    manufacturer: Option<String>,
    product: Option<String>,
    serial_number: Option<String>,
    device_index: Option<u8>,
    ant_device_number: Option<u16>,
}

impl DeviceInfo {
    pub fn new() -> Self {
        Self {
            manufacturer: None,
            product: None,
            product_name: None,
            serial_number: None,
            software_version: None,
            hardware_version: None,
            battery_status: None,
            battery_voltage: None,
            device_index: None,
            device_type: None,
            ant_device_number: None,
            ant_transmission_type: None,
            ant_network: None,
            raw_fields: HashMap::new(),
        }
    }

    /// Returns a display name for the device
    pub fn display_name(&self) -> String {
        // Try product_name first
        if let Some(name) = &self.product_name {
            return name.clone();
        }
        
        // Try manufacturer + product
        if let (Some(manufacturer), Some(product)) = (&self.manufacturer, &self.product) {
            return format!("{} {}", manufacturer, product);
        }
        
        // Try just product
        if let Some(product) = &self.product {
            return product.clone();
        }
        
        // Try just manufacturer
        if let Some(manufacturer) = &self.manufacturer {
            return manufacturer.clone();
        }
        
        // Try device type
        if let Some(device_type) = &self.device_type {
            return device_type.clone();
        }
        
        // Fallback
        "Unknown Device".to_string()
    }

    /// Creates a unique key for deduplication
    fn key(&self) -> DeviceKey {
        DeviceKey {
            manufacturer: self.manufacturer.clone(),
            product: self.product.clone(),
            serial_number: self.serial_number.clone(),
            device_index: self.device_index,
            ant_device_number: self.ant_device_number,
        }
    }
}

impl Default for DeviceInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// Extracts unique device information from a FIT file
/// 
/// # Arguments
/// * `path` - Path to the FIT file
/// 
/// # Returns
/// A vector of unique devices found in the file, deduplicated by their key fields
/// 
/// # Errors
/// Returns an error if the file cannot be read or parsed
pub fn extract_device_info<P: AsRef<Path>>(path: P) -> Result<Vec<DeviceInfo>> {
    let path = path.as_ref();
    let data = std::fs::read(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let records = fitparser::from_bytes(&data)
        .with_context(|| format!("Failed to parse FIT file: {}", path.display()))?;

    let mut seen_keys = HashSet::new();
    let mut devices = Vec::new();

    for record in records {
        if record.kind() != MesgNum::DeviceInfo {
            continue;
        }

        let mut device = DeviceInfo::new();

        for field in record.fields() {
            let name = field.name();
            let value_str = format_value(field.value());

            // Store all fields in raw_fields (except timestamp for dedup)
            if name != "timestamp" {
                device.raw_fields.insert(name.to_string(), value_str.clone());
            }

            match name {
                "manufacturer" => device.manufacturer = Some(value_str),
                "product" => device.product = Some(value_str),
                "product_name" => device.product_name = Some(value_str),
                "serial_number" => {
                    device.serial_number = Some(match field.value() {
                        Value::UInt32z(v) => v.to_string(),
                        _ => value_str,
                    });
                }
                "software_version" => device.software_version = Some(value_str),
                "hardware_version" => device.hardware_version = Some(value_str),
                "battery_status" => device.battery_status = Some(value_str),
                "battery_voltage" => device.battery_voltage = Some(value_str),
                "device_index" => {
                    if let Value::UInt8(v) = field.value() {
                        device.device_index = Some(*v);
                    }
                }
                "device_type" | "source_type" | "antplus_device_type" => {
                    device.device_type = Some(value_str);
                }
                "ant_device_number" => {
                    device.ant_device_number = match field.value() {
                        Value::UInt16z(v) => Some(*v),
                        Value::UInt16(v) => Some(*v),
                        _ => None,
                    };
                }
                "ant_transmission_type" => {
                    device.ant_transmission_type = match field.value() {
                        Value::UInt8z(v) => Some(*v),
                        Value::UInt8(v) => Some(*v),
                        _ => None,
                    };
                }
                "ant_network" => device.ant_network = Some(value_str),
                _ => {}
            }
        }

        // Deduplicate devices based on their unique key
        let key = device.key();
        if seen_keys.insert(key) {
            devices.push(device);
        }
    }

    Ok(devices)
}

/// Formats a FIT value to a human-readable string
fn format_value(value: &Value) -> String {
    match value {
        Value::Timestamp(ts) => ts.to_string(),
        Value::Enum(v) => v.to_string(),
        Value::SInt8(v) => v.to_string(),
        Value::UInt8(v) => v.to_string(),
        Value::SInt16(v) => v.to_string(),
        Value::UInt16(v) => v.to_string(),
        Value::SInt32(v) => v.to_string(),
        Value::UInt32(v) => v.to_string(),
        Value::SInt64(v) => v.to_string(),
        Value::UInt64(v) => v.to_string(),
        Value::UInt8z(v) => v.to_string(),
        Value::UInt16z(v) => v.to_string(),
        Value::UInt32z(v) => v.to_string(),
        Value::UInt64z(v) => v.to_string(),
        Value::Float32(v) => format!("{:.2}", v),
        Value::Float64(v) => format!("{:.2}", v),
        Value::String(v) => v.clone(),
        Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(format_value).collect();
            items.join(", ")
        }
        _ => format!("{:?}", value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_name_with_product_name() {
        let mut device = DeviceInfo::new();
        device.product_name = Some("Garmin Forerunner 945".to_string());
        assert_eq!(device.display_name(), "Garmin Forerunner 945");
    }

    #[test]
    fn test_display_name_with_manufacturer_and_product() {
        let mut device = DeviceInfo::new();
        device.manufacturer = Some("Garmin".to_string());
        device.product = Some("Forerunner 945".to_string());
        assert_eq!(device.display_name(), "Garmin Forerunner 945");
    }

    #[test]
    fn test_display_name_fallback() {
        let device = DeviceInfo::new();
        assert_eq!(device.display_name(), "Unknown Device");
    }

    #[test]
    fn test_device_key_equality() {
        let mut device1 = DeviceInfo::new();
        device1.manufacturer = Some("Garmin".to_string());
        device1.serial_number = Some("123456".to_string());

        let mut device2 = DeviceInfo::new();
        device2.manufacturer = Some("Garmin".to_string());
        device2.serial_number = Some("123456".to_string());

        assert_eq!(device1.key(), device2.key());
    }
}

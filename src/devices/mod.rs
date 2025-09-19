pub mod manager;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
    pub size: u64, // Size in bytes
    pub mount_point: Option<String>,
    pub is_removable: bool,
    pub health_status: HealthStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeviceType {
    HDD,
    SSD,
    USB,
    EMMC,
    SDCARD,
    OTHER,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthStatus {
    Good,
    Warning,
    Critical,
    Unknown,
}

impl DeviceInfo {
    pub fn format_size(&self) -> String {
        let size_gb = self.size as f64 / (1024.0 * 1024.0 * 1024.0);

        if size_gb < 1.0 {
            let size_mb = self.size as f64 / (1024.0 * 1024.0);
            format!("{:.1} MB", size_mb)
        } else if size_gb < 1024.0 {
            format!("{:.1} GB", size_gb)
        } else {
            let size_tb = size_gb / 1024.0;
            format!("{:.1} TB", size_tb)
        }
    }

    pub fn device_type_string(&self) -> &str {
        match self.device_type {
            DeviceType::HDD => "Hard Disk Drive",
            DeviceType::SSD => "Solid State Drive",
            DeviceType::USB => "USB Storage",
            DeviceType::EMMC => "eMMC Storage",
            DeviceType::SDCARD => "SD Card",
            DeviceType::OTHER => "Unknown Device",
        }
    }
}
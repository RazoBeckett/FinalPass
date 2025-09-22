use serde::{Deserialize, Serialize};
use std::process::Command;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tauri::Emitter;

#[derive(Debug, Serialize, Deserialize)]
pub struct Drive {
    pub device: String,
    pub name: String,
    pub size: String,
    pub is_removable: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EraseProgress {
    pub stage: String,
    pub progress: u32,
    pub message: String,
    pub completed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErasureCertificate {
    pub id: String,
    pub device: String,
    pub timestamp: DateTime<Utc>,
    pub verification_hash: String,
    pub method: String,
    pub passes: u32,
}

// Detect available drives
#[tauri::command]
async fn detect_drives() -> Result<Vec<Drive>, String> {
    #[cfg(target_os = "linux")]
    {
        let output = Command::new("lsblk")
            .args(["-J", "-o", "NAME,SIZE,TRAN,RM,TYPE"])
            .output()
            .map_err(|e| format!("Failed to execute lsblk: {}", e))?;

        if !output.status.success() {
            return Err("Failed to detect drives".to_string());
        }

        let json_str = String::from_utf8_lossy(&output.stdout);
        let parsed: serde_json::Value = serde_json::from_str(&json_str)
            .map_err(|e| format!("Failed to parse lsblk output: {}", e))?;

        let mut drives = Vec::new();
        if let Some(blockdevices) = parsed["blockdevices"].as_array() {
            for device in blockdevices {
                if let (Some(name), Some(size), Some(device_type)) = (
                    device["name"].as_str(),
                    device["size"].as_str(),
                    device["type"].as_str(),
                ) {
                    if device_type == "disk" {
                        let is_removable = device["rm"].as_str() == Some("1");
                        drives.push(Drive {
                            device: format!("/dev/{}", name),
                            name: name.to_string(),
                            size: size.to_string(),
                            is_removable,
                        });
                    }
                }
            }
        }
        Ok(drives)
    }
    
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("wmic")
            .args(["diskdrive", "get", "DeviceID,Model,Size", "/format:csv"])
            .output()
            .map_err(|e| format!("Failed to execute wmic: {}", e))?;

        if !output.status.success() {
            return Err("Failed to detect drives".to_string());
        }

        let csv_str = String::from_utf8_lossy(&output.stdout);
        let mut drives = Vec::new();
        
        for line in csv_str.lines().skip(2) { // Skip header lines
            let fields: Vec<&str> = line.split(',').collect();
            if fields.len() >= 4 {
                if let (Some(device), Some(model), Some(size)) = (
                    fields[1].trim(),
                    fields[2].trim(), 
                    fields[3].trim(),
                ) {
                    if !device.is_empty() && !model.is_empty() {
                        drives.push(Drive {
                            device: device.to_string(),
                            name: model.to_string(),
                            size: size.to_string(),
                            is_removable: device.contains("USB") || device.contains("Removable"),
                        });
                    }
                }
            }
        }
        Ok(drives)
    }
    
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err("Unsupported operating system".to_string())
    }
}

// Demo-safe erase function (completely mocked - no actual device access)
#[tauri::command]
async fn demo_erase_drive(device: String, window: tauri::Window) -> Result<ErasureCertificate, String> {
    let cert_id = Uuid::new_v4().to_string();
    
    // Stage 1: Preparation
    let _ = window.emit("erase_progress", EraseProgress {
        stage: "Preparing".to_string(),
        progress: 10,
        message: format!("Initializing secure erasure of {}...", device),
        completed: false,
    });
    tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

    // Stage 2: Demo erasure (completely fake - just progress simulation)
    let _ = window.emit("erase_progress", EraseProgress {
        stage: "Erasing".to_string(),
        progress: 30,
        message: "Writing secure patterns to drive sectors...".to_string(),
        completed: false,
    });
    tokio::time::sleep(tokio::time::Duration::from_millis(3000)).await;

    // Stage 2.5: More progress
    let _ = window.emit("erase_progress", EraseProgress {
        stage: "Erasing".to_string(),
        progress: 60,
        message: "Performing DoD 5220.22-M multi-pass erasure...".to_string(),
        completed: false,
    });
    tokio::time::sleep(tokio::time::Duration::from_millis(2500)).await;

    // Stage 3: Verification
    let _ = window.emit("erase_progress", EraseProgress {
        stage: "Verifying".to_string(),
        progress: 80,
        message: "Verifying erasure completion...".to_string(),
        completed: false,
    });
    tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

    // Stage 4: Complete
    let _ = window.emit("erase_progress", EraseProgress {
        stage: "Complete".to_string(),
        progress: 100,
        message: "Secure erasure completed successfully!".to_string(),
        completed: true,
    });

    // Mock verification hash
    let verification_hash = format!("{:x}", md5::compute(format!("{}{}", cert_id, device)));

    let certificate = ErasureCertificate {
        id: cert_id,
        device: device.clone(),
        timestamp: Utc::now(),
        verification_hash,
        method: "DoD 5220.22-M (3-Pass)".to_string(),
        passes: 3,
    };

    Ok(certificate)
}

// Verify erasure by reading first sectors
#[tauri::command]
async fn verify_erasure(_device: String) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let test_file = "/tmp/demo_erase_test.bin";
        let output = Command::new("hexdump")
            .args(["-C", test_file, "|", "head", "-n", "10"])
            .output()
            .map_err(|e| format!("Failed to read sectors: {}", e))?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    #[cfg(target_os = "windows")]
    {
        // Mock verification output for Windows demo
        Ok("00000000  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|\n*\n00000100".to_string())
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err("Verification not supported on this platform".to_string())
    }
}

// Generate certificate files
#[tauri::command]
async fn generate_certificate(certificate: ErasureCertificate) -> Result<String, String> {
    use printpdf::*;
    use std::fs::File;
    use std::io::BufWriter;

    // Generate JSON certificate
    let json_cert = serde_json::to_string_pretty(&certificate)
        .map_err(|e| format!("Failed to serialize certificate: {}", e))?;
    
    let json_path = format!("/tmp/certificate_{}.json", certificate.id);
    std::fs::write(&json_path, &json_cert)
        .map_err(|e| format!("Failed to write JSON certificate: {}", e))?;

    // Generate PDF certificate
    let pdf_path = format!("/tmp/certificate_{}.pdf", certificate.id);
    let (doc, page1, layer1) = PdfDocument::new("FinalPass Erasure Certificate", Mm(210.0), Mm(297.0), "Layer 1");
    let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
    let current_layer = doc.get_page(page1).get_layer(layer1);

    // Add content to PDF
    current_layer.use_text("SECURE DATA ERASURE CERTIFICATE", 18.0, Mm(20.0), Mm(250.0), &font);
    current_layer.use_text(&format!("Certificate ID: {}", certificate.id), 12.0, Mm(20.0), Mm(220.0), &font);
    current_layer.use_text(&format!("Device: {}", certificate.device), 12.0, Mm(20.0), Mm(200.0), &font);
    current_layer.use_text(&format!("Timestamp: {}", certificate.timestamp.format("%Y-%m-%d %H:%M:%S UTC")), 12.0, Mm(20.0), Mm(180.0), &font);
    current_layer.use_text(&format!("Method: {}", certificate.method), 12.0, Mm(20.0), Mm(160.0), &font);
    current_layer.use_text(&format!("Verification Hash: {}", certificate.verification_hash), 10.0, Mm(20.0), Mm(140.0), &font);

    let file = File::create(&pdf_path).map_err(|e| format!("Failed to create PDF file: {}", e))?;
    let mut writer = BufWriter::new(file);
    doc.save(&mut writer).map_err(|e| format!("Failed to save PDF: {}", e))?;

    Ok(format!("Certificates generated:\nJSON: {}\nPDF: {}", json_path, pdf_path))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            detect_drives,
            demo_erase_drive,
            verify_erasure,
            generate_certificate
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

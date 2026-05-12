use crate::device_info::{extract_device_info, DeviceInfo};
use egui::{Color32, RichText};
use std::path::PathBuf;

pub struct FitDeviceViewerApp {
    devices: Vec<DeviceInfo>,
    selected_device: Option<usize>,
    file_path: Option<PathBuf>,
    error_message: Option<String>,
    show_raw_fields: bool,
}

impl FitDeviceViewerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            devices: Vec::new(),
            selected_device: None,
            file_path: None,
            error_message: None,
            show_raw_fields: false,
        }
    }

    fn load_file(&mut self, path: PathBuf) {
        match extract_device_info(&path) {
            Ok(devices) => {
                self.devices = devices;
                self.file_path = Some(path);
                self.selected_device = if self.devices.is_empty() {
                    None
                } else {
                    Some(0)
                };
                self.error_message = None;
            }
            Err(e) => {
                // Show full error chain for better debugging
                self.error_message = Some(format!("Failed to load file: {:#}", e));
                self.devices.clear();
                self.selected_device = None;
            }
        }
    }

    fn format_device_info(&self, device: &DeviceInfo) -> String {
        let mut info = String::new();
        info.push_str(&format!("=== {} ===\n\n", device.display_name()));

        if let Some(v) = &device.manufacturer {
            info.push_str(&format!("Manufacturer: {}\n", v));
        }
        if let Some(v) = &device.product {
            info.push_str(&format!("Product: {}\n", v));
        }
        if let Some(v) = &device.product_name {
            info.push_str(&format!("Product Name: {}\n", v));
        }
        if let Some(v) = &device.serial_number {
            info.push_str(&format!("Serial Number: {}\n", v));
        }
        if let Some(v) = &device.software_version {
            info.push_str(&format!("Software Version: {}\n", v));
        }
        if let Some(v) = &device.hardware_version {
            info.push_str(&format!("Hardware Version: {}\n", v));
        }
        if let Some(v) = &device.battery_status {
            info.push_str(&format!("Battery Status: {}\n", v));
        }
        if let Some(v) = &device.battery_voltage {
            info.push_str(&format!("Battery Voltage: {} V\n", v));
        }
        if let Some(v) = &device.device_type {
            info.push_str(&format!("Device Type: {}\n", v));
        }
        if let Some(v) = device.device_index {
            info.push_str(&format!("Device Index: {}\n", v));
        }

        if device.ant_device_number.is_some()
            || device.ant_transmission_type.is_some()
            || device.ant_network.is_some()
        {
            info.push_str("\n--- ANT+ Information ---\n");
            if let Some(v) = device.ant_device_number {
                info.push_str(&format!("ANT Device Number: {}\n", v));
            }
            if let Some(v) = device.ant_transmission_type {
                info.push_str(&format!("ANT Transmission Type: {}\n", v));
            }
            if let Some(v) = &device.ant_network {
                info.push_str(&format!("ANT Network: {}\n", v));
            }
        }

        info
    }
}

impl eframe::App for FitDeviceViewerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top panel with file controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("📂 Open FIT File").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("FIT files", &["fit", "FIT"])
                        .pick_file()
                    {
                        self.load_file(path);
                    }
                }

                if let Some(path) = &self.file_path {
                    ui.separator();
                    ui.label(
                        RichText::new(
                            path.file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("Unknown"),
                        )
                        .monospace()
                        .small(),
                    );
                }
            });
            ui.add_space(4.0);
        });

        // Error banner
        let mut dismiss_error = false;
        if let Some(error) = &self.error_message {
            let error_text = error.clone();
            egui::TopBottomPanel::top("error_panel").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::RED, format!("⚠ Error: {}", error_text));
                    if ui.small_button("✖ Dismiss").clicked() {
                        dismiss_error = true;
                    }
                });
            });
        }
        if dismiss_error {
            self.error_message = None;
        }

        // Left panel with device list
        egui::SidePanel::left("device_list")
            .resizable(true)
            .default_width(250.0)
            .min_width(150.0)
            .show(ctx, |ui| {
                ui.heading("Devices");
                ui.separator();

                if self.devices.is_empty() {
                    ui.label(RichText::new("No devices found").italics().weak());
                    ui.label(
                        RichText::new("Open a FIT file to view device info")
                            .small()
                            .weak(),
                    );
                } else {
                    ui.label(format!("{} device(s) found", self.devices.len()));
                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (idx, device) in self.devices.iter().enumerate() {
                            let is_selected = self.selected_device == Some(idx);
                            let text = device.display_name();

                            let response = ui.selectable_label(is_selected, &text);
                            if response.clicked() {
                                self.selected_device = Some(idx);
                            }

                            // Show manufacturer as subtitle if different from display name
                            if let Some(mfg) = &device.manufacturer {
                                if !text.contains(mfg) {
                                    ui.indent(format!("mfg_{}", idx), |ui| {
                                        ui.label(RichText::new(mfg).small().weak());
                                    });
                                }
                            }
                        }
                    });
                }
            });

        // Central panel with device details
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(idx) = self.selected_device {
                if let Some(device) = self.devices.get(idx) {
                    // Clone device to avoid borrow checker issues
                    let device = device.clone();
                    
                    ui.horizontal(|ui| {
                        ui.heading(&device.display_name());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Copy to clipboard button
                            if ui.button("📋 Copy Info").clicked() {
                                let info = self.format_device_info(&device);
                                ui.ctx().copy_text(info);
                            }
                            ui.checkbox(&mut self.show_raw_fields, "Show all fields");
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        // Main device info
                        egui::Grid::new("device_info_grid")
                            .num_columns(2)
                            .spacing([40.0, 8.0])
                            .striped(true)
                            .show(ui, |ui| {
                                if let Some(v) = &device.manufacturer {
                                    ui.label(RichText::new("Manufacturer").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = &device.product {
                                    ui.label(RichText::new("Product").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = &device.product_name {
                                    ui.label(RichText::new("Product Name").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = &device.serial_number {
                                    ui.label(RichText::new("Serial Number").strong());
                                    ui.label(RichText::new(v).monospace());
                                    ui.end_row();
                                }

                                if let Some(v) = &device.software_version {
                                    ui.label(RichText::new("Software Version").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = &device.hardware_version {
                                    ui.label(RichText::new("Hardware Version").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = &device.battery_status {
                                    ui.label(RichText::new("Battery Status").strong());
                                    let color = match v.to_lowercase().as_str() {
                                        "good" | "ok" => Color32::GREEN,
                                        "low" => Color32::YELLOW,
                                        "critical" => Color32::RED,
                                        _ => Color32::GRAY,
                                    };
                                    ui.label(RichText::new(v).color(color));
                                    ui.end_row();
                                }

                                if let Some(v) = &device.battery_voltage {
                                    ui.label(RichText::new("Battery Voltage").strong());
                                    ui.label(format!("{} V", v));
                                    ui.end_row();
                                }

                                if let Some(v) = &device.device_type {
                                    ui.label(RichText::new("Device Type").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = device.device_index {
                                    ui.label(RichText::new("Device Index").strong());
                                    ui.label(v.to_string());
                                    ui.end_row();
                                }

                                // Additional fields from raw_fields
                                if let Some(v) = device.raw_fields.get("charge") {
                                    ui.label(RichText::new("Charge").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }

                                if let Some(v) = device.raw_fields.get("calibration") {
                                    ui.label(RichText::new("Calibration").strong());
                                    ui.label(v);
                                    ui.end_row();
                                }
                            });

                        // ANT+ info section
                        if device.ant_device_number.is_some()
                            || device.ant_transmission_type.is_some()
                            || device.ant_network.is_some()
                        {
                            ui.add_space(16.0);
                            ui.heading(RichText::new("ANT+ Information").size(16.0));
                            ui.separator();

                            egui::Grid::new("ant_info_grid")
                                .num_columns(2)
                                .spacing([40.0, 8.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    if let Some(v) = device.ant_device_number {
                                        ui.label(RichText::new("ANT Device Number").strong());
                                        ui.label(v.to_string());
                                        ui.end_row();
                                    }

                                    if let Some(v) = device.ant_transmission_type {
                                        ui.label(RichText::new("ANT Transmission Type").strong());
                                        ui.label(v.to_string());
                                        ui.end_row();
                                    }

                                    if let Some(v) = &device.ant_network {
                                        ui.label(RichText::new("ANT Network").strong());
                                        ui.label(v);
                                        ui.end_row();
                                    }
                                });
                        }

                        // Raw fields section
                        if self.show_raw_fields && !device.raw_fields.is_empty() {
                            ui.add_space(16.0);
                            ui.heading(RichText::new("All Fields").size(16.0));
                            ui.separator();

                            let mut fields: Vec<_> = device.raw_fields.iter().collect();
                            fields.sort_by_key(|(k, _)| *k);

                            egui::Grid::new("raw_fields_grid")
                                .num_columns(2)
                                .spacing([40.0, 4.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    for (key, value) in fields {
                                        ui.label(RichText::new(key).monospace().small());
                                        ui.label(RichText::new(value).small());
                                        ui.end_row();
                                    }
                                });
                        }
                    });
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new("Select a device from the list or open a FIT file").weak(),
                    );
                });
            }
        });
    }
}

//! The Design panel's Roblox section: the screen the selection is in, its problems on each device
//! and each of the device's screen sizes (a click selects the layer), and what the export can't
//! convert exactly.

use serde::Serialize;
use studcraft_core::roblox::{Finding, Severity};

use super::Screen;
use crate::Bridge;

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub screen: Screen,
    /// The chosen device tab.
    pub device: &'static str,
    pub devices: Vec<DeviceReport>,
    /// What the export can't convert exactly (it still exports).
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeviceReport {
    pub id: &'static str,
    pub name: &'static str,
    /// No problem fails the check (warnings may remain).
    pub passed: bool,
    /// The design's own problems (every size), then each size's (`size` says which).
    pub findings: Vec<Finding>,
    /// The screen sizes the device is checked at.
    pub sizes: Vec<SizeReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SizeReport {
    pub id: &'static str,
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
    pub passed: bool,
    /// Problems that fail the check at this size.
    pub problems: usize,
}

impl Bridge {
    /// The Roblox section for the selection's screen (`None`: no screen, or Roblox mode off).
    pub fn roblox_report(&mut self) -> Option<Report> {
        let device = self.device();
        let c = self.checked()?;
        let (screen, id) = (c.screen.clone(), figcraft_doc::NodeId(c.key.2));
        let devices = c
            .devices
            .iter()
            .map(|d| DeviceReport {
                id: d.device.id,
                name: d.device.name,
                passed: d.fails() == 0,
                findings: d.findings().cloned().collect(),
                sizes: d
                    .sizes
                    .iter()
                    .map(|s| SizeReport {
                        id: s.size.id,
                        name: s.size.name,
                        width: s.size.width,
                        height: s.size.height,
                        passed: s.passed(),
                        problems: s.findings.iter().filter(|f| f.severity == Severity::Fail).count(),
                    })
                    .collect(),
            })
            .collect();
        let doc = self.session.doc().ok()?;
        let warnings = match studcraft_export::export(doc, id, &studcraft_export::Options::default()) {
            Ok(e) => e.warnings,
            Err(e) => vec![e],
        };
        Some(Report { screen, device, devices, warnings })
    }
}

//! Roblox mode on the canvas (prototype v4's device tabs): PC | Phone | Console, each with a dot
//! for the screen the selection is in (problems, or all passed), and the chosen device drawn over
//! that screen: the device's whole screen around it, the edges the game covers or a TV may cut,
//! the phone's thumbstick and jump button, and the layers with problems. The Design panel's
//! Roblox section ([`Report`]) lists the problems and what the export can't convert exactly.
//!
//! The checks are `studcraft-core`'s (`roblox::check_device`: the design's own problems, then each
//! of the device's screen sizes) on the layers as `studcraft-export` reads them, the same as
//! `studcraft.roblox.check`; this only keeps them per revision and draws them. Each layer with a
//! problem is outlined with its plain-words fix beside it.

mod report;
mod studio;

pub use report::{DeviceReport, Report};
pub use studio::StudioExport;

use figcraft_doc::Document;
use serde::Serialize;
use studcraft_core::project;
use studcraft_core::roblox::{self, Device, Finding, Rect, Severity, SizeCheck};
use studcraft_export::check::{items, screen_of};

use crate::Bridge;

/// The tab chosen until the person picks another.
const FIRST: &str = "pc";

#[derive(Default)]
pub(crate) struct State {
    device: Option<&'static str>,
    cache: Option<Checked>,
    sent: Option<Tabs>,
}

/// The selection's screen checked on every device, for one revision of one document.
struct Checked {
    /// The document's uid and revision, and the screen's id.
    key: (u64, u64, u64),
    screen: Screen,
    /// The screen's top-left on the page.
    origin: (f64, f64),
    devices: Vec<DeviceCheck>,
    /// The screen frame's design size.
    design: (f64, f64),
}

/// One device tab's result: the design's own problems, then each screen size.
struct DeviceCheck {
    device: &'static Device,
    design: Vec<Finding>,
    sizes: Vec<SizeCheck>,
}

impl DeviceCheck {
    /// Every finding: the design's, then each size's.
    fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.design.iter().chain(self.sizes.iter().flat_map(|s| s.findings.iter()))
    }

    fn fails(&self) -> usize {
        self.findings().filter(|f| f.severity == Severity::Fail).count()
    }
}

/// A Roblox screen: a top-level frame.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Screen {
    pub id: String,
    pub name: String,
}

/// The device tabs.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tabs {
    /// The chosen tab.
    pub device: &'static str,
    /// The screen the selection is in.
    pub screen: Option<Screen>,
    pub tabs: Vec<Tab>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tab {
    pub id: &'static str,
    pub name: &'static str,
    pub dot: TabDot,
    /// Problems that fail the check on this device.
    pub problems: usize,
}

/// A tab's dot: no screen selected, all passed, or problems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TabDot {
    None,
    Pass,
    Fail,
}

/// The chosen device over the screen, in canvas pixels (`[x, y, w, h]`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Marks {
    pub device: &'static str,
    /// "Phone 844 × 390": the device's main screen size.
    pub label: String,
    /// The device's whole screen.
    pub screen: [f64; 4],
    /// Where the interface may go.
    pub safe: [f64; 4],
    /// The rest of the screen: the top bar, a notch, the edge a TV may cut.
    pub covered: Vec<[f64; 4]>,
    /// The touch controls the game draws (the phone's thumbstick and jump button).
    pub controls: Vec<Zone>,
    /// The layers with problems on this device; `fail` ones break the check.
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Zone {
    pub label: &'static str,
    pub rect: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub rect: [f64; 4],
    pub fail: bool,
    /// The plain-words fix of its first problem (a failing one first).
    pub fix: String,
    /// How many problems the layer has on this device.
    pub count: usize,
}

/// The devices the file `doc` designs for (its project settings; every device when it says
/// nothing). A device turned off has no tab and isn't checked.
pub(crate) fn project_devices(doc: &Document) -> Vec<&'static Device> {
    project::devices(doc.studcraft.get(project::DEVICES_KEY).map(String::as_str))
}

/// Two decimals are plenty for screen pixels.
fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// `whole` minus `inner`, as up to four bands (top, bottom, left, right).
fn around(whole: Rect, inner: Rect) -> Vec<Rect> {
    let (right, bottom) = (inner.x + inner.w, inner.y + inner.h);
    [
        Rect::new(whole.x, whole.y, whole.w, inner.y - whole.y),
        Rect::new(whole.x, bottom, whole.w, whole.y + whole.h - bottom),
        Rect::new(whole.x, inner.y, inner.x - whole.x, inner.h),
        Rect::new(right, inner.y, whole.x + whole.w - right, inner.h),
    ]
    .into_iter()
    .filter(|r| r.w > 0.5 && r.h > 0.5)
    .collect()
}

impl Bridge {
    /// Choose the device tab `id` (`pc`, `phone`, `console`); a device the project has turned off
    /// is refused.
    pub fn set_device(&mut self, id: &str) -> Result<(), String> {
        let d = roblox::device(id).ok_or_else(|| format!("no Roblox device `{id}`"))?;
        if !self.devices_on().iter().any(|x| x.id == d.id) {
            return Err(format!("{} is turned off for this project", d.name));
        }
        self.roblox.device = Some(d.id);
        Ok(())
    }

    /// The devices the open file designs for.
    fn devices_on(&self) -> Vec<&'static Device> {
        self.session.ds().map(|ds| project_devices(ds.doc.as_ref())).unwrap_or_else(|_| project::devices(None))
    }

    /// The chosen device tab: the first device that is on when the chosen one was turned off.
    pub fn device(&self) -> &'static str {
        let on = self.devices_on();
        let chosen = self.roblox.device.unwrap_or(FIRST);
        if on.iter().any(|d| d.id == chosen) { chosen } else { on.first().map_or(FIRST, |d| d.id) }
    }

    /// The screen the selection is in, checked on every device (kept until the document changes);
    /// `None` with no such screen or Roblox mode off.
    fn checked(&mut self) -> Option<&Checked> {
        if !self.roblox_mode() {
            return None;
        }
        let ds = self.session.ds().ok()?;
        let doc = ds.doc.as_ref();
        let screen = screen_of(doc, *ds.selection.first()?)?;
        let key = (ds.uid, ds.revision, screen.0);
        if self.roblox.cache.as_ref().is_none_or(|c| c.key != key) {
            let (w, h, items) = items(doc, screen).ok()?;
            let origin = doc.world_bounds(screen).map_or((0.0, 0.0), |r| (r.x0, r.y0));
            let devices = project_devices(doc)
                .into_iter()
                .map(|d| {
                    let (design, sizes) = roblox::check_device(d, &items);
                    DeviceCheck { device: d, design, sizes }
                })
                .collect();
            let name = doc.node(screen).map(|n| n.name.clone()).unwrap_or_default();
            self.roblox.cache = Some(Checked { key, screen: Screen { id: screen.to_string(), name }, origin, devices, design: (w, h) });
        }
        self.roblox.cache.as_ref()
    }

    /// The device tabs (`None` with Roblox mode off).
    pub fn device_tabs(&mut self) -> Option<Tabs> {
        if !self.roblox_mode() {
            return None;
        }
        let device = self.device();
        let on = self.devices_on();
        let checked = self.checked();
        let tabs = on
            .into_iter()
            .map(|d| {
                let found = checked.and_then(|c| c.devices.iter().find(|x| x.device.id == d.id));
                let problems = found.map_or(0, DeviceCheck::fails);
                let dot = match found {
                    None => TabDot::None,
                    Some(_) if problems > 0 => TabDot::Fail,
                    Some(_) => TabDot::Pass,
                };
                Tab { id: d.id, name: d.name, dot, problems }
            })
            .collect();
        Some(Tabs { device, screen: checked.map(|c| c.screen.clone()), tabs })
    }

    /// The device tabs when they changed since the last tick sent them.
    pub(crate) fn device_tabs_changed(&mut self) -> Option<Tabs> {
        let tabs = self.device_tabs()?;
        if self.roblox.sent.as_ref() == Some(&tabs) {
            return None;
        }
        self.roblox.sent = Some(tabs.clone());
        Some(tabs)
    }

    /// Send the device tabs at the next tick even if unchanged (the interface started over).
    pub(crate) fn resend_device_tabs(&mut self) {
        self.roblox.sent = None;
    }

    /// The chosen device drawn over the selection's screen: its first (main) screen size, and
    /// the layers with a problem on any of its sizes.
    pub fn device_marks(&mut self) -> Option<Marks> {
        let device = self.device();
        let c = self.checked()?;
        let dc = c.devices.iter().find(|d| d.device.id == device)?;
        let main = dc.sizes.first()?;
        let (d, lay, origin, (dw, dh), tab) = (main.size, main.layout.clone(), c.origin, c.design, dc.device.id);
        // Per layer: failing first, then the first problem's fix, and how many.
        let mut flagged: Vec<(u64, bool, String, usize)> = Vec::new();
        for f in dc.findings() {
            let fail = f.severity == Severity::Fail;
            match flagged.iter_mut().find(|e| e.0 == f.node) {
                Some(e) => {
                    e.3 += 1;
                    if fail && !e.1 {
                        (e.1, e.2) = (true, f.fix.clone());
                    }
                }
                None => flagged.push((f.node, fail, f.fix.clone(), 1)),
            }
        }
        let ds = self.session.ds().ok()?;
        let page = |x: f64, y: f64| ds.view.page_to_screen(x, y);
        // A point on the device's screen, on the page: the screen frame fills the ScreenGui area.
        let (fx, fy) = (dw / lay.area.w.max(1e-6), dh / lay.area.h.max(1e-6));
        let on_device = |x: f64, y: f64| page(origin.0 + (x - lay.area.x) * fx, origin.1 + (y - lay.area.y) * fy);
        let device_rect = |r: Rect| {
            let ((x0, y0), (x1, y1)) = (on_device(r.x, r.y), on_device(r.x + r.w, r.y + r.h));
            [r2(x0), r2(y0), r2(x1 - x0), r2(y1 - y0)]
        };
        let whole = Rect::new(0.0, 0.0, d.width, d.height);
        let problems = flagged
            .into_iter()
            .filter_map(|(node, fail, fix, count)| {
                let b = ds.doc.world_bounds(figcraft_doc::NodeId(node))?;
                let ((x0, y0), (x1, y1)) = (page(b.x0, b.y0), page(b.x1, b.y1));
                Some(Problem { rect: [r2(x0), r2(y0), r2(x1 - x0), r2(y1 - y0)], fail, fix, count })
            })
            .collect();
        Some(Marks {
            device: tab,
            label: d.name.to_string(),
            screen: device_rect(whole),
            safe: device_rect(lay.safe),
            covered: around(whole, lay.safe).into_iter().map(device_rect).collect(),
            controls: roblox::controls(d).into_iter().map(|z| Zone { label: z.label, rect: device_rect(z.rect) }).collect(),
            problems,
        })
    }
}

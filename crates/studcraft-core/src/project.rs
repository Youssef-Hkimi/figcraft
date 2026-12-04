//! A project's own settings, kept inside its file (the document's `studcraft` map, saved with it):
//! the Roblox devices it designs for. A file with no entry designs for every device.

use crate::roblox::{DEVICES, Device};

/// The key in the document's `studcraft` map.
pub const DEVICES_KEY: &str = "devices";

/// The devices a project designs for, from its stored text (`"pc,console"`), in the order of
/// [`DEVICES`]. Every device when nothing is stored or the text names no known device.
pub fn devices(stored: Option<&str>) -> Vec<&'static Device> {
    let Some(text) = stored else { return DEVICES.iter().collect() };
    let on: Vec<&str> = text.split(',').map(str::trim).collect();
    let list: Vec<&'static Device> = DEVICES.iter().filter(|d| on.contains(&d.id)).collect();
    if list.is_empty() { DEVICES.iter().collect() } else { list }
}

/// What to store for the devices `ids`: `None` when every device is on (the file keeps nothing).
/// An unknown id or an empty list is refused: a project designs for at least one device.
pub fn store<S: AsRef<str>>(ids: &[S]) -> Result<Option<String>, String> {
    let hint = || DEVICES.iter().map(|d| d.id).collect::<Vec<_>>().join("|");
    if let Some(bad) = ids.iter().map(AsRef::as_ref).find(|id| !DEVICES.iter().any(|d| d.id == *id)) {
        return Err(format!("no Roblox device `{bad}` (devices: {})", hint()));
    }
    let on: Vec<&str> = DEVICES.iter().map(|d| d.id).filter(|id| ids.iter().any(|x| x.as_ref() == *id)).collect();
    match on.len() {
        0 => Err("keep at least one device on".into()),
        n if n == DEVICES.len() => Ok(None),
        _ => Ok(Some(on.join(","))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&'static Device]) -> Vec<&'static str> {
        list.iter().map(|d| d.id).collect()
    }

    #[test]
    fn nothing_stored_means_every_device() {
        assert_eq!(devices(None).len(), DEVICES.len());
        assert_eq!(devices(Some("watch")).len(), DEVICES.len(), "nothing known: every device, never none");
    }

    #[test]
    fn stored_devices_round_trip_in_a_fixed_order() {
        let text = store(&["console", "pc", "pc"]).unwrap();
        assert_eq!(text.as_deref(), Some("pc,console"));
        assert_eq!(ids(&devices(text.as_deref())), ["pc", "console"]);
        assert_eq!(store(&["pc", "phone", "console"]).unwrap(), None, "all on: nothing kept");
    }

    #[test]
    fn at_least_one_known_device() {
        assert!(store::<&str>(&[]).is_err());
        assert!(store(&["pc", "tablet"]).unwrap_err().contains("tablet"));
    }
}

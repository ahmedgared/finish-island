//! (3.6.56) The Apps tab: the pinned launcher the old page had (views/apps.js), native.
//! The catalog, pins and running set are nova-services' own (apps.json carries over);
//! this is only what the tab shows. A press brings the app's window forward, or starts
//! it; a right-press always starts a fresh one.
use serde_json::Value;

/// One app as the tab shows it; `icon` is the service's data URL, decoded once by the scene.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct App {
    pub id: String,
    pub name: String,
    pub icon: String,
}

/// How many pinned apps the grid holds (6 x 2, as the page showed).
pub const SHOWN: usize = 12;
/// Rows of the add-picker in sight.
pub const PICK_ROWS: usize = 7;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct View {
    pub pinned: Vec<App>,
    pub catalog: Vec<App>,
    /// ids with a window open (the dot under the icon)
    pub running: Vec<String>,
    /// the catalog is known (the scan settled)
    pub ready: bool,
    /// the add-picker is open over the grid
    pub picker: bool,
    pub query: String,
    /// the picker's first row in sight
    pub at: usize,
    /// removing: a cross on every tile
    pub editing: bool,
}

fn apps(v: &Value) -> Vec<App> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| App {
                    id: x["id"].as_str().unwrap_or_default().into(),
                    name: x["name"].as_str().unwrap_or_default().into(),
                    icon: x["icon"].as_str().unwrap_or_default().into(),
                })
                .filter(|a| !a.id.is_empty() && !a.name.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

impl View {
    pub fn set_pinned(&mut self, v: &Value) {
        self.pinned = apps(v);
        self.ready = true;
    }
    pub fn set_catalog(&mut self, v: &Value) {
        self.catalog = apps(v);
        self.ready = true;
    }
    pub fn set_running(&mut self, v: &Value) {
        self.running = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    }
    pub fn is_running(&self, id: &str) -> bool {
        self.running.iter().any(|r| r == id)
    }
    pub fn is_pinned(&self, id: &str) -> bool {
        self.pinned.iter().any(|a| a.id == id)
    }
    /// The picker's rows: the catalog the query leaves, as the page filtered it.
    pub fn filtered(&self) -> Vec<&App> {
        let q = self.query.trim().to_lowercase();
        self.catalog.iter().filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q)).take(150).collect()
    }
    pub fn last(&self) -> usize {
        self.filtered().len().saturating_sub(PICK_ROWS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_picker_filters_by_name() {
        let mut v = View::default();
        v.set_catalog(&json!([
            {"id": "a", "name": "Google Chrome", "icon": ""},
            {"id": "b", "name": "Telegram", "icon": ""},
            {"id": "", "name": "Nameless", "icon": ""},
        ]));
        assert_eq!(v.catalog.len(), 2);
        v.query = "tele".into();
        assert_eq!(v.filtered().len(), 1);
        assert_eq!(v.filtered()[0].id, "b");
        v.query = "zzz".into();
        assert!(v.filtered().is_empty());
        assert_eq!(v.last(), 0);
    }
}

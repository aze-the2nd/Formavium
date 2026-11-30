//! Mehrere geöffnete Dokumente: je Tab eine eigene [`Session`].
//!
//! Tabs gehören keinem Fenster: Ein Fenster zeigt die Tabs, deren Kennung
//! es kennt, und kann sie an ein anderes Fenster abgeben. Die Sitzung mit
//! Dokument, Verlauf und Vorschau bleibt dabei dieselbe.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use formavium_render::Engine;
use serde_json::{json, Value as Json};

use crate::Session;

pub struct Hub {
    engine: Arc<dyn Engine>,
    library_dir: Option<PathBuf>,
    tabs: BTreeMap<String, Session>,
    next: u64,
}

impl Hub {
    pub fn new(engine: Arc<dyn Engine>, library_dir: Option<PathBuf>) -> Self {
        Hub {
            engine,
            library_dir,
            tabs: BTreeMap::new(),
            next: 1,
        }
    }

    /// Neuer, leerer Tab.
    pub fn new_tab(&mut self) -> String {
        let id = format!("t{}", self.next);
        self.next += 1;
        let mut session = Session::new(Arc::clone(&self.engine));
        session.set_library_dir(self.library_dir.clone());
        self.tabs.insert(id.clone(), session);
        id
    }

    pub fn session(&mut self, tab: &str) -> Result<&mut Session, String> {
        self.tabs
            .get_mut(tab)
            .ok_or_else(|| format!("Tab „{tab}“ ist nicht offen"))
    }

    pub fn library_dir(&self) -> Option<&std::path::Path> {
        self.library_dir.as_deref()
    }

    /// Tab, in dem eine Datei schon offen ist.
    fn tab_with(&self, path: &std::path::Path, except: &str) -> Option<&str> {
        let wanted = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        self.tabs.iter().find_map(|(id, s)| {
            let p = s.path()?;
            let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned());
            (id != except && p == wanted).then_some(id.as_str())
        })
    }

    /// Befehl für einen Tab. `tab_new`, `tab_close` und `tabs` gelten dem
    /// Hub selbst.
    pub fn call(&mut self, tab: &str, name: &str, args: &Json) -> Result<Json, String> {
        match name {
            "tab_new" => Ok(json!({ "tab": self.new_tab() })),
            "tab_close" => {
                self.tabs.remove(tab);
                Ok(json!({ "closed": tab }))
            }
            "tabs" => Ok(Json::Array(
                self.tabs
                    .iter()
                    .map(|(id, s)| {
                        let mut v = s.summary();
                        v["tab"] = json!(id);
                        v
                    })
                    .collect(),
            )),
            "open" => {
                if let Some(path) = args.get("path").and_then(Json::as_str) {
                    if let Some(other) = self.tab_with(std::path::Path::new(path), tab) {
                        return Ok(json!({ "already_open": other }));
                    }
                }
                self.session(tab)?.call(name, args)
            }
            _ => self.session(tab)?.call(name, args),
        }
    }
}

// Helm plugin: Messenger.
#![windows_subsystem = "windows"]

use helm_web::{
    WebAdapter, host,
    sdk::{InstanceInfo, Item, Map, Value},
};

struct Messenger;

impl WebAdapter for Messenger {
    fn script(&self, _: &InstanceInfo) -> String {
        include_str!("../adapters/messenger.js").into()
    }
    fn opts(&self) -> Map<String, Value> {
        let stale = host().config().get("stale_hours").and_then(Value::as_u64).unwrap_or(24);
        Map::from_iter([("stale".to_string(), stale.into())])
    }
    fn panel_selector(&self) -> &'static str {
        "[role=main]"
    }
    // Messenger mounts its dialogs outside the conversation, so only the conversation's siblings are hidden.
    fn panel_isolate(&self) -> bool {
        true
    }
    fn panel_width(&self) -> u32 {
        800
    }
    // A chat stays the same item while its latest message doesn't change.
    fn notify_key(&self, item: &Item) -> Option<String> {
        Some(format!("{}\n{}", item.key, item.preview))
    }
}

fn main() {
    helm_web::run(Messenger)
}

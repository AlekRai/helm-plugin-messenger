// Helm plugin: Messenger.
#![windows_subsystem = "windows"]

use helm_web::{
    WebAdapter, host,
    sdk::{InstanceInfo, Item, Map, Value},
};

struct Messenger;

fn publish_schema() {
    use helm_web::sdk::{Field, FieldKind, Section, SettingsSchema, json};
    let field = |key: &str, label: &str, help: &str, default: Value, kind: FieldKind| Field {
        key: key.into(),
        label: label.into(),
        help: help.into(),
        default,
        kind,
    };
    let schema = SettingsSchema {
        sections: vec![Section {
            title: "Messenger".into(),
            fields: vec![field(
                "stale_hours",
                "Ignore old reaction-only unreads (hours)",
                "Chats whose only unread activity is a reaction older than this don't count; 0 counts them all.",
                json!(24),
                FieldKind::Number { min: Some(0.0), max: Some(720.0), step: Some(1.0) },
            )],
        }],
        instance_fields: vec![
            field("url", "Address", "", json!("https://www.messenger.com/"), FieldKind::Url { placeholder: String::new() }),
            field(
                "profile",
                "Browser profile",
                "Instances that share a profile share their logins.",
                json!("main"),
                FieldKind::Text { placeholder: String::new() },
            ),
            helm_web::mic_field(),
        ],
    };
    host().settings_schema(schema);
}

impl WebAdapter for Messenger {
    fn started(&self, _inst: &InstanceInfo) {
        publish_schema();
    }
    fn config_changed(&self) {
        publish_schema();
    }
    fn script(&self, inst: &InstanceInfo) -> String {
        let mic = inst.settings.get("mic").and_then(Value::as_str).unwrap_or("");
        format!("window.__opts.mic = {};\n{}", Value::from(mic), include_str!("../adapters/messenger.js"))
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

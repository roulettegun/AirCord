//! Port of Equicord/Vencord's CallIdleOff: prevents automatic disconnection
//! when left alone in a DM or group voice call.

use crate::{Category, Plugin, PluginMeta, SettingDef};

pub const ID: &str = "CallIdleOff";

pub struct CallIdleOff;

impl Plugin for CallIdleOff {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CallIdleOff",
            description: "Prevents automatic idle disconnection when left alone in a DM or group voice call.",
            authors: &["AirCord"],
            vencord_equivalent: Some("CallIdleOff"),
            default_enabled: false,
            category: Category::VoiceAndVideo,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "maxIdleHours",
            "Safety auto-leave limit",
            "Optional safety cap so an overnight call doesn't stay open forever.",
            "never",
            &[("never", "Never disconnect"), ("2", "After 2 hours"), ("6", "After 6 hours")],
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rencord;

    #[test]
    fn registers_and_reads_timeout_setting() {
        let r = Rencord::load(None);
        let entry = r.entries().iter().find(|e| e.meta.id == ID).expect("CallIdleOff registered");
        assert_eq!(entry.settings.text("maxIdleHours"), "never");
    }
}

//! Native AirCord port of FakeVoice (Fake Mute / Fake Deafen).
//!
//! Decouples the `self_mute` / `self_deaf` flags sent over Discord Gateway op 4
//! (`VOICE_STATE_UPDATE`) from the local audio engine's mute/deafen gates so
//! other participants see you as muted or deafened while you continue hearing
//! and speaking normally.

use crate::{Category, Plugin, PluginMeta, SettingDef};

pub const ID: &str = "FakeVoice";

pub struct FakeVoice;

/// Given real local mute/deafen and FakeVoice toggles, returns the
/// `(gateway_mute, gateway_deaf)` pair to send in Gateway op 4 while local
/// audio continues using `(real_mute || real_deaf, real_deaf)`.
pub fn gateway_override(
    real_mute: bool,
    real_deaf: bool,
    fake_mute: bool,
    fake_deaf: bool,
) -> (bool, bool) {
    let gw_deaf = real_deaf || fake_deaf;
    let gw_mute = real_mute || real_deaf || fake_mute || fake_deaf;
    (gw_mute, gw_deaf)
}

/// Multi-language built-in tutorial text for the FakeVoice floating panel &
/// settings screen.
pub fn tutorial_text(lang: &str) -> (&'static str, &'static str) {
    match lang {
        "pt-br" => (
            "Como usar o FakeVoice",
            "1. Entre em qualquer canal de voz ou chamada DM.\n\
             2. Ative Fake Mute ou Fake Deafen no painel flutuante (ou aqui).\n\
             3. O AirCord envia o op 4 automaticamente — não precisa mutar/desmutar manualmente.\n\
             4. Outros verão seu microfone/fone mutado, mas você continua ouvindo e falando normalmente.",
        ),
        "id" => (
            "Cara pakai FakeVoice",
            "1. Masuk ke voice channel atau panggilan DM mana saja.\n\
             2. Aktifkan Fake Mute atau Fake Deafen di panel mengambang (atau di sini).\n\
             3. AirCord langsung mengirim op 4 otomatis — tidak perlu mute/unmute manual.\n\
             4. Orang lain melihat mic/headphone kamu mute, tapi kamu tetap bisa mendengar dan berbicara normal.",
        ),
        "es" => (
            "Cómo usar FakeVoice",
            "1. Únete a cualquier canal de voz o llamada DM.\n\
             2. Activa Fake Mute o Fake Deafen en el panel flotante (o aquí).\n\
             3. AirCord envía op 4 automáticamente — sin tener que silenciar manualmente.\n\
             4. Los demás verán tu micrófono/auriculares silenciados, pero seguirás escuchando y hablando normal.",
        ),
        _ => (
            "How to use FakeVoice",
            "1. Join any voice channel or DM call.\n\
             2. Toggle Fake Mute or Fake Deafen in the floating panel (or here).\n\
             3. AirCord syncs Gateway op 4 instantly — no manual mute/unmute sync needed.\n\
             4. Everyone else sees your mic/headset muted, while you still hear and talk normally.",
        ),
    }
}

impl Plugin for FakeVoice {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "FakeVoice",
            description: "Show as muted or deafened to others in voice calls while still hearing and speaking normally. Includes a compact floating panel and multi-language guide.",
            authors: &["AirCord", "papaai", "mald"],
            vencord_equivalent: Some("FakeDeafen"),
            default_enabled: false,
            category: Category::VoiceAndVideo,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "fakeMute",
                "Fake Mute",
                "Report your microphone as muted to Discord while keeping your local mic live.",
                false,
            ),
            SettingDef::bool(
                "fakeDeafen",
                "Fake Deafen",
                "Report your headphones and microphone as deafened to Discord while keeping local audio and mic live.",
                false,
            ),
            SettingDef::bool(
                "showFloatingPanel",
                "Show floating control panel in calls",
                "Display a compact draggable FakeVoice toggle panel while connected to a voice call.",
                true,
            ),
            SettingDef::select(
                "tutorialLang",
                "Tutorial language",
                "Language used for the built-in FakeVoice guide.",
                "en",
                &[
                    ("en", "English"),
                    ("pt-br", "Português (BR)"),
                    ("id", "Bahasa Indonesia"),
                    ("es", "Español"),
                ],
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_gateway_voice_state_without_muting_local_audio() {
        // Real audio is unmuted/undeafened, Fake Mute enabled -> gateway sees mute=true, deaf=false.
        assert_eq!(gateway_override(false, false, true, false), (true, false));
        // Fake Deafen enabled -> gateway sees mute=true, deaf=true.
        assert_eq!(gateway_override(false, false, false, true), (true, true));
        // Both off -> passes real state straight through.
        assert_eq!(gateway_override(false, false, false, false), (false, false));
        assert_eq!(gateway_override(true, false, false, false), (true, false));
        assert_eq!(gateway_override(false, true, false, false), (true, true));
    }

    #[test]
    fn tutorial_covers_all_four_languages() {
        for lang in ["en", "pt-br", "id", "es"] {
            let (title, body) = tutorial_text(lang);
            assert!(!title.is_empty());
            assert!(body.contains("op 4"));
        }
    }
}

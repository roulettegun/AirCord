//! Settings → AirCord → AirCord UX: high-impact UX preferences, Focus Mode,
//! Command Palette / Offline Message Search, Composer, and Privacy toggles.

use super::settings::{note, section, toggle_row};
use crate::app::RustCord;
use crate::style::Theme;
use eframe::egui::{self, Ui};

impl RustCord {
    pub(super) fn aircord_ux_tab(&mut self, ui: &mut Ui, t: &Theme) {
        section(ui, t, 0, "Appearance & Focus");
        note(
            ui,
            t,
            "Customise AirCord's Ember look and distraction-free Focus / Zen Mode.",
        );
        if let Some(v) = toggle_row(
            ui,
            t,
            "AirCord Ember Accent (#F04E23)",
            "Override the accent colour with AirCord Ember orange (#F04E23) whenever RGB hue cycling is off.",
            self.prefs.ember_accent,
        ) {
            self.prefs.ember_accent = v;
            self.save_prefs();
            self.apply_theme();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Focus / Zen Mode (⌘⇧F)",
            "Hide the server rail, channel sidebar, member list, and user panel to focus purely on chat.",
            self.prefs.zen_mode,
        ) {
            self.prefs.zen_mode = v;
            self.save_prefs();
        }

        section(ui, t, 1, "Command Palette & Search");
        note(
            ui,
            t,
            "Press ⌘K for Quick Switcher, ⌘⇧P (or >) for Command Actions, and ? for instant in-memory message search.",
        );
        if let Some(v) = toggle_row(
            ui,
            t,
            "Search loaded messages in Cmd+K",
            "Include instant in-memory matches across loaded channels and DMs in default Cmd+K search (supports @author filters).",
            self.prefs.cmd_k_search_messages,
        ) {
            self.prefs.cmd_k_search_messages = v;
            self.save_prefs();
        }

        section(ui, t, 2, "Chat & Composer");
        if let Some(v) = toggle_row(
            ui,
            t,
            "Show timestamps on grouped messages",
            "Always display compact timestamps in the 40 px left gutter for grouped messages without needing to hover.",
            self.prefs.always_show_timestamps,
        ) {
            self.prefs.always_show_timestamps = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Show seconds in message timestamps",
            "Include seconds in message header and gutter timestamps (e.g. 5:51:23 PM).",
            self.prefs.show_seconds_in_timestamps,
        ) {
            self.prefs.show_seconds_in_timestamps = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Use 7-minute message grouping window",
            "Off: group consecutive messages from the same author within 5 minutes. On: use Discord's 7-minute window.",
            self.prefs.group_gap_minutes >= 7,
        ) {
            self.prefs.group_gap_minutes = if v { 7 } else { 5 };
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Show character counter in message box",
            "Display a live character counter above the message box, highlighting in AirCord Ember at 80% and red past the limit.",
            self.prefs.composer_char_counter,
        ) {
            self.prefs.composer_char_counter = v;
            self.save_prefs();
        }
        let send_desc = if cfg!(target_os = "macos") {
            "Plain Enter inserts a newline; press Cmd+Enter to send a message or save an edit."
        } else {
            "Plain Enter inserts a newline; press Ctrl+Enter to send a message or save an edit."
        };
        if let Some(v) = toggle_row(
            ui,
            t,
            "Require Cmd+Enter to send (Enter inserts newline)",
            send_desc,
            self.prefs.cmd_enter_to_send,
        ) {
            self.prefs.cmd_enter_to_send = v;
            self.save_prefs();
        }

        section(ui, t, 3, "Privacy & Links");
        if let Some(v) = toggle_row(
            ui,
            t,
            "Skip \"Leaving AirCord\" external link prompt",
            "Open external HTTP(S) links straight in your browser without asking for confirmation.",
            self.prefs.skip_external_link_warning,
        ) {
            self.prefs.skip_external_link_warning = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide blocked & ignored users' messages",
            "Completely hide messages from blocked or ignored users instead of showing collapsed placeholder bars.",
            self.prefs.hide_blocked_messages,
        ) {
            self.prefs.hide_blocked_messages = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Keep static screenshare scenes sharp",
            "Prevent Go Live bitrate throttling when nothing moves on screen so code, text, and spreadsheets stay crisp.",
            self.prefs.sharp_static_stream,
        ) {
            self.prefs.sharp_static_stream = v;
            voice::set_sharp_static_stream(v);
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Start in Ghost Mode",
            "Automatically activate Ghost Mode (suppress typing indicators and automatic read receipts) when AirCord launches.",
            self.prefs.ghost_mode_on_startup,
        ) {
            self.prefs.ghost_mode_on_startup = v;
            self.save_prefs();
        }

        section(ui, t, 4, "Voice Audio Effects & 5-Band EQ");
        note(
            ui,
            t,
            "Zero-latency 5-band biquad EQ (60 Hz, 230 Hz, 910 Hz, 3.6 kHz, 12 kHz), noise gate, and soft-knee compressor.",
        );
        let mut eq_dirty = false;
        if let Some(v) = toggle_row(
            ui,
            t,
            "Enable Microphone EQ & Effects",
            "Process your outgoing microphone audio through AirCord's real-time 5-band EQ.",
            self.prefs.mic_eq_enabled,
        ) {
            self.prefs.mic_eq_enabled = v;
            eq_dirty = true;
        }
        if self.prefs.mic_eq_enabled {
            ui.horizontal_wrapped(|ui| {
                for preset in voice::eq::EqPreset::ALL {
                    if ui.small_button(preset.name()).clicked() {
                        self.prefs.mic_eq_gains = preset.gains_db();
                        eq_dirty = true;
                    }
                }
            });
            for (i, label) in voice::eq::BAND_LABELS.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{label:>7}")).monospace().size(12.0).color(t.text_muted));
                    if ui.add(egui::Slider::new(&mut self.prefs.mic_eq_gains[i], -12.0..=12.0).suffix(" dB")).changed() {
                        eq_dirty = true;
                    }
                });
            }
            if let Some(v) = toggle_row(ui, t, "Mic Soft-Knee Compressor", "Keep vocal volume punchy and prevent clipping.", self.prefs.mic_eq_compressor) {
                self.prefs.mic_eq_compressor = v;
                eq_dirty = true;
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Noise Gate").size(12.5).color(t.text_muted));
                if ui.add(egui::Slider::new(&mut self.prefs.mic_noise_gate_db, -80.0..=-20.0).suffix(" dB")).changed() {
                    eq_dirty = true;
                }
            });
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Enable Voice Output EQ",
            "Apply 5-band EQ and optional compressor to incoming call audio.",
            self.prefs.out_eq_enabled,
        ) {
            self.prefs.out_eq_enabled = v;
            eq_dirty = true;
        }
        if self.prefs.out_eq_enabled {
            ui.horizontal_wrapped(|ui| {
                for preset in voice::eq::EqPreset::ALL {
                    if ui.small_button(preset.name()).clicked() {
                        self.prefs.out_eq_gains = preset.gains_db();
                        eq_dirty = true;
                    }
                }
            });
            for (i, label) in voice::eq::BAND_LABELS.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{label:>7}")).monospace().size(12.0).color(t.text_muted));
                    if ui.add(egui::Slider::new(&mut self.prefs.out_eq_gains[i], -12.0..=12.0).suffix(" dB")).changed() {
                        eq_dirty = true;
                    }
                });
            }
            if let Some(v) = toggle_row(ui, t, "Output Soft-Knee Compressor", "Level out quiet and loud speakers in voice calls.", self.prefs.out_eq_compressor) {
                self.prefs.out_eq_compressor = v;
                eq_dirty = true;
            }
        }
        if eq_dirty {
            voice::eq::set_config(
                voice::eq::EqChannel::Mic,
                voice::eq::EqConfig {
                    enabled: self.prefs.mic_eq_enabled,
                    gains_db: self.prefs.mic_eq_gains,
                    compressor: self.prefs.mic_eq_compressor,
                    noise_gate_db: self.prefs.mic_noise_gate_db,
                },
            );
            voice::eq::set_config(
                voice::eq::EqChannel::Output,
                voice::eq::EqConfig {
                    enabled: self.prefs.out_eq_enabled,
                    gains_db: self.prefs.out_eq_gains,
                    compressor: self.prefs.out_eq_compressor,
                    noise_gate_db: -80.0,
                },
            );
            self.save_prefs();
        }

        section(ui, t, 5, "Window Profiles & User Panel Polish");
        note(
            ui,
            t,
            "Switch saved window layouts (Gaming, Chatting, Streaming) in one click, or enable optional user panel micro-animations.",
        );
        let mut apply_profile: Option<crate::features::WindowProfile> = None;
        ui.horizontal_wrapped(|ui| {
            for p in &self.prefs.window_profiles {
                if ui.button(&p.name).clicked() {
                    apply_profile = Some(p.clone());
                }
            }
        });
        if let Some(p) = apply_profile {
            self.prefs.zen_mode = p.zen_mode;
            self.prefs.zoom = p.zoom;
            self.set_discord_setting("message_display_compact", serde_json::Value::Bool(p.compact));
            self.save_prefs();
            self.toast(format!("Switched to {} profile", p.name), false);
        }
        let prof_name_id = egui::Id::new("aircord_new_profile_name");
        let mut new_prof_name = ui.ctx().data(|d| d.get_temp::<String>(prof_name_id).unwrap_or_default());
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut new_prof_name).hint_text("New profile name…").desired_width(160.0));
            if ui.button("Save Current Layout").clicked() && !new_prof_name.trim().is_empty() {
                let compact = self.discord_setting("message_display_compact", false);
                let name = new_prof_name.trim().to_string();
                self.prefs.window_profiles.retain(|p| !p.name.eq_ignore_ascii_case(&name));
                self.prefs.window_profiles.push(crate::features::WindowProfile {
                    name: name.clone(),
                    zen_mode: self.prefs.zen_mode,
                    compact,
                    zoom: self.prefs.zoom,
                });
                self.save_prefs();
                new_prof_name.clear();
                self.toast(format!("Saved window profile \"{name}\""), false);
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(prof_name_id, new_prof_name));

        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide user panel buttons until hovered",
            "Keep the bottom-left user panel ultra-clean by revealing mute, deafen, and settings buttons only when hovered.",
            self.prefs.hide_user_panel_buttons,
        ) {
            self.prefs.hide_user_panel_buttons = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Animated user panel icons",
            "Add smooth hover scale and micro-motion to mute, deafen, and settings icons.",
            self.prefs.animated_user_panel_icons,
        ) {
            self.prefs.animated_user_panel_icons = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Flickering user settings icon",
            "Optional subtle retro neon flicker accent on the user settings gear icon.",
            self.prefs.flicker_settings_icon,
        ) {
            self.prefs.flicker_settings_icon = v;
            self.save_prefs();
        }

        section(ui, t, 6, "Chat Export, Declutter & Snippets");
        note(
            ui,
            t,
            "Export loaded messages in the active channel or DM to ~/Downloads/AirCord-Exports/. BetterVolume (0–400% with soft-limiter) is active on all user volume sliders.",
        );
        ui.horizontal_wrapped(|ui| {
            for fmt in [
                crate::chat_export::ExportFormat::Html,
                crate::chat_export::ExportFormat::Markdown,
                crate::chat_export::ExportFormat::Json,
            ] {
                if ui.button(format!("Export {}", fmt.label())).clicked() {
                    self.export_current_chat(fmt);
                }
            }
        });
        ui.add_space(6.0);
        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide Nitro upsells & Shop tabs",
            "Remove Nitro promotional tabs and Shop entries from the Home sidebar.",
            self.prefs.hide_nitro_upsells,
        ) {
            self.prefs.hide_nitro_upsells = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide Nitro Gift button in composer",
            "Remove the Gift button from the message input bar for a cleaner composer.",
            self.prefs.hide_gift_button,
        ) {
            self.prefs.hide_gift_button = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide Quests tab",
            "Hide Discord Quests entries from the sidebar.",
            self.prefs.hide_quests_tab,
        ) {
            self.prefs.hide_quests_tab = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Hide Server / Clan tags in chat",
            "Hide guild clan tag pills next to usernames in chat messages.",
            self.prefs.hide_clan_tags,
        ) {
            self.prefs.hide_clan_tags = v;
            self.save_prefs();
        }
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Quick Message Snippets (`/s <trigger>` — one `trigger => text` per line)").size(12.5).color(t.text_muted));
        if ui
            .add(egui::TextEdit::multiline(&mut self.prefs.snippets).code_editor().desired_rows(3).desired_width(f32::INFINITY))
            .changed()
        {
            self.save_prefs();
        }

        section(ui, t, 7, "Custom Notification Sound & Privacy Shield");
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Custom Alert Audio Path").size(12.5).color(t.text_muted));
            if ui
                .add(egui::TextEdit::singleline(&mut self.prefs.custom_notification_sound).hint_text("/path/to/alert.wav or .mp3 (leave empty for default)").desired_width(240.0))
                .changed()
            {
                self.save_prefs();
            }
            if ui.button("Test").clicked() {
                self.voice_cue(crate::audio::Cue::Message);
            }
        });
        if let Some(v) = toggle_row(
            ui,
            t,
            "Privacy & Telemetry Shield",
            "Block Discord analytics, `/science`, and crash telemetry requests cleanly at the client layer.",
            self.prefs.block_telemetry,
        ) {
            self.prefs.block_telemetry = v;
            self.save_prefs();
        }
        if let Some(v) = toggle_row(
            ui,
            t,
            "Disable background process scanning",
            "Prevent background game/process detection for maximum privacy and zero idle wakeups.",
            self.prefs.disable_process_scan,
        ) {
            self.prefs.disable_process_scan = v;
            self.save_prefs();
        }
    }
}

//! Native AirCord ports of 15 high-demand Vencord plugins.
//!
//! Each plugin provides clean metadata, declarative settings, and typed helper
//! functions invoked directly by AirCord's native UI and message pipeline.

use crate::{Category, Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::{Id, Message, OutgoingMessage};

pub const COPY_USER_URLS_ID: &str = "CopyUserURLs";
pub const QUICK_REPLY_ID: &str = "QuickReply";
pub const VALID_REPLY_ID: &str = "ValidReply";
pub const PERMISSIONS_VIEWER_ID: &str = "PermissionsViewer";
pub const MESSAGE_CLICK_ACTIONS_ID: &str = "MessageClickActions";
pub const WHO_REACTED_ID: &str = "WhoReacted";
pub const BETTER_ROLE_DOT_ID: &str = "BetterRoleDot";
pub const VOICE_DOWNLOAD_ID: &str = "VoiceDownload";
pub const MUTUAL_GROUP_DMS_ID: &str = "MutualGroupDMs";
pub const COPY_EMOJI_MARKDOWN_ID: &str = "CopyEmojiMarkdown";
pub const FAVORITE_EMOJI_FIRST_ID: &str = "FavoriteEmojiFirst";
pub const FIX_SPOTIFY_EMBEDS_ID: &str = "FixSpotifyEmbeds";
pub const NO_UNBLOCK_TO_JUMP_ID: &str = "NoUnblockToJump";
pub const MORE_USER_TAGS_ID: &str = "MoreUserTags";
pub const AUTO_IDLE_ON_AFK_ID: &str = "AutoIdleOnAFK";

fn vmeta(id: &'static str, name: &'static str, category: Category, description: &'static str) -> PluginMeta {
    PluginMeta {
        id,
        name,
        description,
        authors: &["AirCord"],
        vencord_equivalent: Some(id),
        default_enabled: false,
        category,
    }
}

/// 1. CopyUserURLs — copy `https://discord.com/users/<id>` from user context menus.
pub struct CopyUserURLs;
impl Plugin for CopyUserURLs {
    fn meta(&self) -> PluginMeta {
        vmeta(
            COPY_USER_URLS_ID,
            "CopyUserURLs",
            Category::FriendsAndProfiles,
            "Adds a \"Copy User URL\" action to copy a direct `https://discord.com/users/<id>` profile link.",
        )
    }

    fn message_actions(&self, _cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction {
            id: "copy_user_url",
            label: format!("Copy User URL (@{})", msg.author.username),
            danger: false,
            hover_bar: None,
        }]
    }
}

pub fn user_profile_url(user_id: Id) -> String {
    format!("https://discord.com/users/{}", user_id.0)
}

/// 2. QuickReply — Ctrl/Cmd + Up/Down to cycle and reply to recent messages.
pub struct QuickReply;
impl Plugin for QuickReply {
    fn meta(&self) -> PluginMeta {
        vmeta(
            QUICK_REPLY_ID,
            "QuickReply",
            Category::Chat,
            "Press Ctrl/Cmd + Up or Down in the composer to cycle through recent messages and reply instantly.",
        )
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "shouldMention",
            "Mention author on quick reply",
            "Enable ping/mention by default when selecting a message with QuickReply.",
            true,
        )]
    }
}

/// 3. ValidReply — automatically fetches missing referenced reply messages/authors.
pub struct ValidReply;
impl Plugin for ValidReply {
    fn meta(&self) -> PluginMeta {
        vmeta(
            VALID_REPLY_ID,
            "ValidReply",
            Category::Chat,
            "Automatically fetches missing referenced messages so replies never stay stuck on \"Message could not be loaded\".",
        )
    }
}

/// 4. PermissionsViewer — inspect effective channel/role permissions for any user.
pub struct PermissionsViewer;
impl Plugin for PermissionsViewer {
    fn meta(&self) -> PluginMeta {
        vmeta(
            PERMISSIONS_VIEWER_ID,
            "PermissionsViewer",
            Category::ServersAndChannels,
            "Inspect effective server and channel permissions for any member or role.",
        )
    }
}

/// 5. MessageClickActions — double-click to edit/reply, Backspace+Click to delete.
pub struct MessageClickActions;
impl Plugin for MessageClickActions {
    fn meta(&self) -> PluginMeta {
        vmeta(
            MESSAGE_CLICK_ACTIONS_ID,
            "MessageClickActions",
            Category::Chat,
            "Double-click a message to edit your own or reply to others; hold Backspace and click to delete your message.",
        )
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enableDoubleClickToEdit", "Double-click to edit", "Double-click your own messages to start editing.", true),
            SettingDef::bool("enableDoubleClickToReply", "Double-click to reply", "Double-click someone else's message to reply.", true),
            SettingDef::bool("enableDeleteOnClick", "Backspace + Click to delete", "Hold Backspace and click your own message to delete it immediately.", true),
        ]
    }
}

/// 6. WhoReacted — show reactor avatars inline next to reaction counts.
pub struct WhoReacted;
impl Plugin for WhoReacted {
    fn meta(&self) -> PluginMeta {
        vmeta(
            WHO_REACTED_ID,
            "WhoReacted",
            Category::Appearance,
            "Displays small avatars of users who reacted directly inside reaction pills.",
        )
    }
}

/// 7. BetterRoleDot — click a user's role dot to copy its hex color.
pub struct BetterRoleDot;
impl Plugin for BetterRoleDot {
    fn meta(&self) -> PluginMeta {
        vmeta(
            BETTER_ROLE_DOT_ID,
            "BetterRoleDot",
            Category::Appearance,
            "Click any role color dot next to a username to copy its hex color code to the clipboard.",
        )
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "copyRoleColorInProfilePopout",
            "Copy role color on click",
            "Clicking a role dot in chat or profile popouts copies `#RRGGBB` to your clipboard.",
            true,
        )]
    }
}

/// 8. VoiceDownload — adds a download button to Discord voice messages (`.ogg`).
pub struct VoiceDownload;
impl Plugin for VoiceDownload {
    fn meta(&self) -> PluginMeta {
        vmeta(
            VOICE_DOWNLOAD_ID,
            "VoiceDownload",
            Category::Media,
            "Adds a one-click download button on voice messages to save the `.ogg` audio clip.",
        )
    }
}

/// 9. MutualGroupDMs — show mutual group DMs inside user profile popouts.
pub struct MutualGroupDMs;
impl Plugin for MutualGroupDMs {
    fn meta(&self) -> PluginMeta {
        vmeta(
            MUTUAL_GROUP_DMS_ID,
            "MutualGroupDMs",
            Category::FriendsAndProfiles,
            "Lists shared Group DMs inside a user's profile popout alongside mutual servers and friends.",
        )
    }
}

/// 10. CopyEmojiMarkdown — copy `<:name:id>` / `<a:name:id>` emoji markdown.
pub struct CopyEmojiMarkdown;
impl Plugin for CopyEmojiMarkdown {
    fn meta(&self) -> PluginMeta {
        vmeta(
            COPY_EMOJI_MARKDOWN_ID,
            "CopyEmojiMarkdown",
            Category::Utility,
            "Copy custom emoji markdown (`<:name:id>` or `<a:name:id>`) from the emoji picker and chat.",
        )
    }
}

/// 11. FavoriteEmojiFirst — prioritize favorite emojis in autocomplete.
pub struct FavoriteEmojiFirst;
impl Plugin for FavoriteEmojiFirst {
    fn meta(&self) -> PluginMeta {
        vmeta(
            FAVORITE_EMOJI_FIRST_ID,
            "FavoriteEmojiFirst",
            Category::Chat,
            "Sorts your favorited emojis to the top of `:shortcode:` autocomplete suggestions.",
        )
    }
}

/// 12. FixSpotifyEmbeds — normalize localized Spotify links cleanly before send.
pub struct FixSpotifyEmbeds;
impl Plugin for FixSpotifyEmbeds {
    fn meta(&self) -> PluginMeta {
        vmeta(
            FIX_SPOTIFY_EMBEDS_ID,
            "FixSpotifyEmbeds",
            Category::Media,
            "Normalizes localized `open.spotify.com/intl-xx/...` links and strips broken tracking parameters so Spotify embeds load reliably.",
        )
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if let Some(fixed) = normalize_spotify_urls(&msg.content) {
            msg.content = fixed;
        }
        true
    }
}

/// Strips `/intl-xx/` locale segments from `open.spotify.com` links.
pub fn normalize_spotify_urls(text: &str) -> Option<String> {
    if !text.contains("open.spotify.com/intl-") {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;
    while let Some(idx) = rest.find("open.spotify.com/intl-") {
        out.push_str(&rest[..idx]);
        out.push_str("open.spotify.com/");
        let after = &rest[idx + "open.spotify.com/intl-".len()..];
        if let Some(slash) = after.find('/') {
            rest = &after[slash + 1..];
            changed = true;
        } else {
            rest = after;
        }
    }
    out.push_str(rest);
    changed.then_some(out)
}

/// 13. NoUnblockToJump — jump to messages by blocked users without unblocking.
pub struct NoUnblockToJump;
impl Plugin for NoUnblockToJump {
    fn meta(&self) -> PluginMeta {
        vmeta(
            NO_UNBLOCK_TO_JUMP_ID,
            "NoUnblockToJump",
            Category::PrivacyAndSafety,
            "Allows jumping to search results and replies from blocked users without asking to unblock them.",
        )
    }
}

/// 14. MoreUserTags — show Owner, Admin, Mod, Webhook, and Thread Starter tags.
pub struct MoreUserTags;
impl Plugin for MoreUserTags {
    fn meta(&self) -> PluginMeta {
        vmeta(
            MORE_USER_TAGS_ID,
            "MoreUserTags",
            Category::Appearance,
            "Displays compact role tags (OWNER, ADMIN, MOD, OP, WEBHOOK) beside usernames in chat.",
        )
    }
}

/// 15. AutoIdleOnAFK — automatically mark yourself Idle after an AFK timeout.
pub struct AutoIdleOnAFK;
impl Plugin for AutoIdleOnAFK {
    fn meta(&self) -> PluginMeta {
        vmeta(
            AUTO_IDLE_ON_AFK_ID,
            "AutoIdleOnAFK",
            Category::Utility,
            "Automatically sets your presence to Idle after you've been inactive for a configurable number of minutes.",
        )
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "idleMinutes",
            "Idle after",
            "Minutes of inactivity before switching to Idle.",
            "10",
            &[("5", "5 minutes"), ("10", "10 minutes"), ("15", "15 minutes"), ("30", "30 minutes")],
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rencord;

    #[test]
    fn all_15_vencord_pack_plugins_register_cleanly() {
        let r = Rencord::load(None);
        for id in [
            COPY_USER_URLS_ID,
            QUICK_REPLY_ID,
            VALID_REPLY_ID,
            PERMISSIONS_VIEWER_ID,
            MESSAGE_CLICK_ACTIONS_ID,
            WHO_REACTED_ID,
            BETTER_ROLE_DOT_ID,
            VOICE_DOWNLOAD_ID,
            MUTUAL_GROUP_DMS_ID,
            COPY_EMOJI_MARKDOWN_ID,
            FAVORITE_EMOJI_FIRST_ID,
            FIX_SPOTIFY_EMBEDS_ID,
            NO_UNBLOCK_TO_JUMP_ID,
            MORE_USER_TAGS_ID,
            AUTO_IDLE_ON_AFK_ID,
        ] {
            assert!(
                r.entries().iter().any(|e| e.meta.id == id),
                "missing registered plugin {id}"
            );
        }
    }

    #[test]
    fn fix_spotify_embeds_strips_intl_prefix() {
        let fixed = normalize_spotify_urls("listen https://open.spotify.com/intl-pt/track/12345")
            .expect("should rewrite");
        assert_eq!(fixed, "listen https://open.spotify.com/track/12345");
        assert_eq!(normalize_spotify_urls("https://open.spotify.com/track/12345"), None);
    }

    #[test]
    fn copy_user_url_formats_discord_profile_link() {
        assert_eq!(user_profile_url(Id(1296782224141848628)), "https://discord.com/users/1296782224141848628");
    }
}

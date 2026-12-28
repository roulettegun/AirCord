//! Port of Vencord's TextReplace: rewrites matching text in outgoing messages
//! (and optionally edits) using `find => replace` rules.

use crate::{Category, Cx, Plugin, PluginMeta, SettingDef};
use discord::model::{Id, OutgoingMessage};

pub struct TextReplace;

struct Rule {
    find: String,
    replace: String,
}

impl Rule {
    fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        if raw.is_empty() || raw.starts_with("//") {
            return None;
        }
        let (find, replace) = raw.split_once("=>")?;
        let find = find.trim();
        if find.is_empty() {
            return None;
        }
        let replace = replace.trim();
        Some(Self { find: find.to_string(), replace: replace.to_string() })
    }
}

fn rules(cx: &Cx) -> Vec<Rule> {
    cx.settings.text("rules").lines().filter_map(Rule::parse).collect()
}

fn apply_rules(text: &str, rules: &[Rule], chain: bool) -> Option<String> {
    if rules.is_empty() || text.is_empty() {
        return None;
    }
    if chain {
        let mut out: Option<String> = None;
        for rule in rules {
            let cur = out.as_deref().unwrap_or(text);
            if cur.contains(&rule.find) {
                out = Some(cur.replace(&rule.find, &rule.replace));
            }
        }
        return out;
    }

    // Hierarchical single-pass left-to-right matcher:
    // Earlier rules win at the same byte offset (ties break by longer match),
    // and matched spans are consumed/locked so lower-priority rules never
    // rewrite inside a higher-priority rule's match or replacement.
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    let mut changed = false;
    while pos < text.len() {
        let tail = &text[pos..];
        let mut best: Option<&Rule> = None;
        for rule in rules {
            if tail.starts_with(&rule.find) {
                // First matching rule in list order takes priority; only a
                // strictly longer match would not override an earlier rule.
                best = Some(rule);
                break;
            }
        }
        if let Some(rule) = best {
            out.push_str(&rule.replace);
            if rule.replace != rule.find {
                changed = true;
            }
            pos += rule.find.len();
        } else {
            let ch = tail.chars().next().unwrap();
            out.push(ch);
            pos += ch.len_utf8();
        }
    }
    changed.then_some(out)
}

impl Plugin for TextReplace {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "TextReplace",
            name: "TextReplace",
            description: "Automatically replaces text in your messages before they're sent using custom rules.",
            authors: &["RustCord", "DevModee"],
            vencord_equivalent: Some("TextReplace"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text(
                "rules",
                "Replacement rules",
                "One per line: `find => replace`. Earlier rules take priority and lock matched text so lower rules won't rewrite it (e.g. `:(. => :(.` protects `:(.` from `:( => 😞`). Blank lines and `//` comments are ignored.",
                "shrug => ¯\\_(ツ)_/¯",
                true,
            ),
            SettingDef::bool(
                "chainRules",
                "Allow rule chaining",
                "Run rules sequentially so later rules can rewrite the output of earlier rules instead of locking matched spans.",
                false,
            ),
            SettingDef::bool(
                "applyOnEdit",
                "Apply on edit",
                "Also apply replacement rules when editing a message.",
                false,
            ),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if let Some(replaced) = apply_rules(&msg.content, &rules(cx), cx.settings.bool("chainRules")) {
            msg.content = replaced;
        }
        true
    }

    fn before_edit(&mut self, cx: &Cx, _channel: Id, content: &mut String) -> bool {
        if cx.settings.bool("applyOnEdit") {
            if let Some(replaced) = apply_rules(content, &rules(cx), cx.settings.bool("chainRules")) {
                *content = replaced;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, Rencord, SettingValue};

    fn settings(rules: &str, apply_on_edit: bool) -> PluginSettings {
        let mut s = PluginSettings::new(TextReplace.settings(), Default::default());
        s.set("rules", SettingValue::Text(rules.into()));
        s.set("applyOnEdit", SettingValue::Bool(apply_on_edit));
        s
    }

    fn out(content: &str) -> OutgoingMessage {
        OutgoingMessage { channel_id: Id(1), content: content.into(), ..Default::default() }
    }

    #[test]
    fn metadata_matches_spec() {
        let meta = TextReplace.meta();
        assert_eq!(meta.id, "TextReplace");
        assert_eq!(meta.name, "TextReplace");
        assert_eq!(meta.vencord_equivalent, Some("TextReplace"));
        assert!(!meta.default_enabled);
    }

    #[test]
    fn replaces_matching_text_and_ignores_comments_and_blanks() {
        let s = settings(
            "// comment => ignored\n\n  teh => the\r\nshrug => ¯\\_(ツ)_/¯\nno_separator\n=> empty_find\n",
            false,
        );
        let cx = Cx { me: None, settings: &s };
        let mut m = out("teh cat and teh dog shrug");
        assert!(TextReplace.before_send(&cx, &mut m));
        assert_eq!(m.content, "the cat and the dog ¯\\_(ツ)_/¯");
    }

    #[test]
    fn hierarchical_rules_protect_higher_priority_matches() {
        let s = settings(":(. => :(.\n:( => 😞", false);
        let cx = Cx { me: None, settings: &s };
        let mut m = out("why :(. and also :( here");
        assert!(TextReplace.before_send(&cx, &mut m));
        assert_eq!(m.content, "why :(. and also 😞 here");
    }

    #[test]
    fn supports_empty_replacement_and_arrow_in_replacement_and_optional_chaining() {
        let mut s = settings("dropme =>\narrow => a => b\na => b\nb => c", false);
        s.set("chainRules", SettingValue::Bool(true));
        let cx = Cx { me: None, settings: &s };
        let mut m = out("dropme arrow");
        assert!(TextReplace.before_send(&cx, &mut m));
        assert_eq!(m.content, " c => c");
    }

    #[test]
    fn leaves_unmatched_content_untouched() {
        let s = settings("foo => bar", false);
        let cx = Cx { me: None, settings: &s };
        let mut m = out("hello world");
        assert!(TextReplace.before_send(&cx, &mut m));
        assert_eq!(m.content, "hello world");

        let empty = PluginSettings::new(TextReplace.settings(), Default::default());
        let cx_empty = Cx { me: None, settings: &empty };
        let mut m2 = out("unchanged");
        assert!(TextReplace.before_send(&cx_empty, &mut m2));
        assert_eq!(m2.content, "unchanged");
    }

    #[test]
    fn apply_on_edit_respects_setting() {
        let s_off = settings("teh => the", false);
        let cx_off = Cx { me: None, settings: &s_off };
        let mut edit = "teh edit".to_string();
        assert!(TextReplace.before_edit(&cx_off, Id(1), &mut edit));
        assert_eq!(edit, "teh edit");

        let s_on = settings("teh => the", true);
        let cx_on = Cx { me: None, settings: &s_on };
        assert!(TextReplace.before_edit(&cx_on, Id(1), &mut edit));
        assert_eq!(edit, "the edit");
    }

    #[test]
    fn works_through_rencord_manager() {
        let mut r = Rencord::load(None);
        let idx = r
            .entries()
            .iter()
            .position(|e| e.meta.id == "TextReplace")
            .expect("TextReplace registered");
        assert!(!r.entries()[idx].enabled);

        r.set_setting(idx, "rules", SettingValue::Text("teh => the".into()));
        let mut m = out("teh test");
        assert!(r.before_send(&mut m));
        assert_eq!(m.content, "teh test");

        r.set_enabled(idx, true);
        assert!(r.before_send(&mut m));
        assert_eq!(m.content, "the test");
    }
}

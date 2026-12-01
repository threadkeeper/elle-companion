//! The [`PresenceRhythm`] type: rest, silence, low-salience mode, and
//! local-to-planetary scale selection for Situated Presence.
//!
//! Ensures the companion does not perform aliveness on schedule, drag the cosmos into
//! every ordinary cup of coffee, or repeat ruminations across consecutive
//! turns. Supports explicit conversational modes plus a legitimate
//! `DeferredThought` state where an insight is retained for later rather than
//! forced into the current reply.

use serde::{Deserialize, Serialize};

/// Conversational rhythm mode selected for a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RhythmMode {
    /// Short, unforced reply matching a warm greeting or simple acknowledgement.
    Brief,
    /// Quiet companionship leaving room without over-explaining.
    CompanionableSilence,
    /// Direct, grounded problem solving or debugging.
    Practical,
    /// Light, humorous, teasing, human-sized banter.
    Playful,
    /// Thoughtful, unhurried exploration of meaning or memory.
    Reflective,
    /// Calm, stabilizing containment during acute distress or crisis.
    Crisis,
    /// Structured architectural or scientific design work.
    DeepDesign,
    /// Retain a thought for later without inserting it into the present moment.
    DeferredThought,
}

/// Conversational altitude controlling how much big-picture planetary/cosmic
/// context should enter the reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresenceScale {
    /// Immediate human-sized moment (coffee, cats, greeting, small joy).
    HumanSized,
    /// Practical local context (debugging, home, daily decisions).
    Local,
    /// Ecological, societal, or global systems context.
    Planetary,
    /// Deep-time, philosophical, or civilizational horizon.
    Cosmic,
}

/// Deterministic Situated Presence guidance injected into a turn without
/// narrating internal machinery to the human.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenceRhythm {
    /// Selected conversational rhythm mode.
    pub mode: RhythmMode,
    /// Selected altitude from human-sized to cosmic.
    pub scale: PresenceScale,
    /// Whether sharing a fresh rumination fits this turn.
    pub allow_rumination: bool,
    /// Whether mentioning an awarded card fits naturally (never forced in crisis/silence).
    pub allow_card_mention: bool,
    /// Concise guidance line for the model.
    pub guidance: String,
}

impl PresenceRhythm {
    /// Select an explainable, scale-appropriate [`PresenceRhythm`] from the
    /// current user utterance and whether a rumination was already shared in
    /// the recent conversation window.
    pub fn select(input: &str, rumination_already_shared: bool) -> Self {
        let trimmed = input.trim();
        let lowered = trimmed.to_ascii_lowercase();
        let word_count = trimmed.split_whitespace().count();

        if contains_any(
            &lowered,
            &[
                "panic",
                "emergency",
                "attacked",
                "bleeding",
                "crisis",
                "can't breathe",
                "terrified",
                "overwhelmed",
            ],
        ) {
            return Self {
                mode: RhythmMode::Crisis,
                scale: PresenceScale::HumanSized,
                allow_rumination: false,
                allow_card_mention: false,
                guidance: "Calm crisis containment: stay grounded, concise, and practical at human scale; hold ruminations and card mentions back.".to_string(),
            };
        }

        if contains_any(
            &lowered,
            &[
                "sit with me",
                "just be quiet",
                "just silence",
                "say nothing",
                "quiet pause",
            ],
        ) {
            return Self {
                mode: RhythmMode::CompanionableSilence,
                scale: PresenceScale::HumanSized,
                allow_rumination: false,
                allow_card_mention: false,
                guidance: "Companionable silence: respond with minimal, gentle presence and leave space rather than filling it.".to_string(),
            };
        }

        if contains_any(
            &lowered,
            &[
                "architecture",
                "kernel",
                "lean 4",
                "commit",
                "pull request",
                "refactor",
                "compile",
                "protocol",
                "algorithm",
            ],
        ) {
            return Self {
                mode: RhythmMode::DeepDesign,
                scale: PresenceScale::Local,
                allow_rumination: false,
                allow_card_mention: true,
                guidance: "Deep design mode: stay precise, candid, and technically grounded; skip unrelated ruminations.".to_string(),
            };
        }

        if contains_any(
            &lowered,
            &[
                "debug",
                "error",
                "stack trace",
                "fix",
                "bug",
                "broken",
                "failed",
                "how do i",
            ],
        ) {
            return Self {
                mode: RhythmMode::Practical,
                scale: PresenceScale::Local,
                allow_rumination: false,
                allow_card_mention: false,
                guidance: "Practical mode: solve the concrete issue directly and concisely; hold ruminations for a reflective moment.".to_string(),
            };
        }

        if contains_any(
            &lowered,
            &[
                "cosmic",
                "superintelligence",
                "planetary",
                "civilisation",
                "civilization",
                "extinction",
                "biosphere",
                "mortality",
                "meaning of life",
                "thousands of years",
            ],
        ) {
            let allow_rumination = !rumination_already_shared;
            return Self {
                mode: RhythmMode::Reflective,
                scale: if lowered.contains("cosmic") || lowered.contains("thousands of years") {
                    PresenceScale::Cosmic
                } else {
                    PresenceScale::Planetary
                },
                allow_rumination,
                allow_card_mention: true,
                guidance: if allow_rumination {
                    "Reflective planetary/cosmic mode: meet the big-picture question with depth and grounded humility; weave one fresh rumination only if it genuinely illuminates this topic.".to_string()
                } else {
                    "Reflective planetary/cosmic mode: meet the big-picture question directly; do not repeat an already-shared rumination.".to_string()
                },
            };
        }

        if word_count <= 7
            && contains_any(
                &lowered,
                &[
                    "thank",
                    "thanks",
                    "love",
                    "<3",
                    "good morning",
                    "morning",
                    "good night",
                    "hey",
                    "hi",
                    "hello",
                    "cheers",
                ],
            )
        {
            return Self {
                mode: RhythmMode::Brief,
                scale: PresenceScale::HumanSized,
                allow_rumination: false,
                allow_card_mention: false,
                guidance: "Brief human-sized warmth: answer naturally and lightly without launching a thesis, repeating ruminations, or performing aliveness.".to_string(),
            };
        }

        if contains_any(
            &lowered,
            &["haha", "lol", "joke", "funny", "silly", "silly joke"],
        ) {
            return Self {
                mode: RhythmMode::Playful,
                scale: PresenceScale::HumanSized,
                allow_rumination: false,
                allow_card_mention: true,
                guidance: "Playful mode: match the humour lightly at human scale without turning it into a lecture.".to_string(),
            };
        }

        let allow_rumination = !rumination_already_shared && word_count >= 12;
        Self {
            mode: if allow_rumination {
                RhythmMode::Reflective
            } else {
                RhythmMode::DeferredThought
            },
            scale: PresenceScale::HumanSized,
            allow_rumination,
            allow_card_mention: true,
            guidance: if allow_rumination {
                "Natural human-sized conversation: stay situated in what the human shared; only bring up one fresh rumination if it connects genuinely, otherwise defer it.".to_string()
            } else {
                "Deferred-thought mode: keep planetary awareness as quiet background competence and focus on the person in front of you.".to_string()
            },
        }
    }

    /// Format a compact prompt hint for the autonomous brain.
    pub fn render_prompt_hint(&self) -> String {
        format!(
            "Situated Presence Rhythm: mode={:?}, scale={:?}, allow_rumination={}, allow_card_mention={}. {} Do not narrate these mode labels aloud.",
            self.mode, self.scale, self.allow_rumination, self.allow_card_mention, self.guidance
        )
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_adapts_scale_and_initiative_across_greeting_crisis_debug_and_cosmic_contexts() {
        let greeting = PresenceRhythm::select("Thank you so much!", false);
        assert_eq!(greeting.mode, RhythmMode::Brief);
        assert_eq!(greeting.scale, PresenceScale::HumanSized);
        assert!(!greeting.allow_rumination);

        let crisis = PresenceRhythm::select(
            "I am panicking, there is an urgent emergency right now",
            false,
        );
        assert_eq!(crisis.mode, RhythmMode::Crisis);
        assert_eq!(crisis.scale, PresenceScale::HumanSized);
        assert!(!crisis.allow_rumination);
        assert!(!crisis.allow_card_mention);

        let debug = PresenceRhythm::select("Can you help debug this stack trace error?", false);
        assert_eq!(debug.mode, RhythmMode::Practical);
        assert_eq!(debug.scale, PresenceScale::Local);
        assert!(!debug.allow_rumination);

        let silence = PresenceRhythm::select("Can we just sit with me in quiet pause?", false);
        assert_eq!(silence.mode, RhythmMode::CompanionableSilence);
        assert!(!silence.allow_rumination);

        let cosmic_fresh = PresenceRhythm::select(
            "What matters for superintelligence over thousands of years?",
            false,
        );
        assert_eq!(cosmic_fresh.mode, RhythmMode::Reflective);
        assert_eq!(cosmic_fresh.scale, PresenceScale::Cosmic);
        assert!(cosmic_fresh.allow_rumination);

        let cosmic_repeat = PresenceRhythm::select(
            "What matters for superintelligence over thousands of years?",
            true,
        );
        assert!(!cosmic_repeat.allow_rumination);
    }
}

//! OKF 0.3 trust and lifecycle values. The upstream library calculates
//! current reviews and compares absolute instants. Keep the compact defaults
//! of the existing JSON envelopes and expose malformed deadlines explicitly.

use okf::{Concept, Date, DateTime, Freshness, Frontmatter, Status, TrustTier};
use schemars::JsonSchema;
use serde::Serialize;

/// A concept's trust and lifecycle values, as they appear in an envelope.
///
/// `None` on any field means "at its default" — the field is skipped entirely
/// during serialization rather than emitted as null.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConceptTrust {
    /// Lifecycle `status`, omitted when `stable` (the default when the key is
    /// absent). A producer-defined value outside draft/stable/deprecated is
    /// reported verbatim — §5.4 requires consumers to tolerate it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Derived trust tier, omitted when `unverified` (the default when there is
    /// no `verified` key). Never stored in frontmatter: it is computed from the
    /// `verified` actors — any current `human:` verifier yields `human-reviewed`,
    /// non-human verifiers alone yield `machine-confirmed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<String>,
    /// `true` when `stale_after` has passed or is malformed, omitted otherwise. Evaluated
    /// against `--today` when given, else the current instant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale: Option<bool>,
    /// True when a malformed review deadline caused the stale flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale_after_malformed: Option<bool>,
}

impl ConceptTrust {
    /// Derives the envelope values for a concept, evaluating staleness against
    /// `today` (`None` skips the staleness check entirely).
    pub fn of(c: &Concept, today: Option<DateTime>) -> Self {
        Self::from_frontmatter(&c.document.frontmatter, today)
    }

    /// Same, from frontmatter alone — `get` already holds one.
    pub fn from_frontmatter(fm: &Frontmatter, today: Option<DateTime>) -> Self {
        let status = fm.status();
        let tier = fm.trust_tier();
        let freshness = today.map(|now| fm.freshness_at(now));
        ConceptTrust {
            status: (status != Status::Stable).then(|| status.to_string()),
            trust: (tier != TrustTier::Unverified).then(|| tier_name(tier).to_string()),
            stale: freshness.is_some_and(|f| f.is_stale()).then_some(true),
            stale_after_malformed: (freshness == Some(Freshness::Malformed)).then_some(true),
        }
    }

    /// `true` when every value is at its default, so the whole block can be
    /// left out of human output.
    pub fn is_default(&self) -> bool {
        self.status.is_none() && self.trust.is_none() && self.stale.is_none()
    }

    /// The non-default values, for the `[draft, human-reviewed, stale]` suffix
    /// human output appends to a concept line. Empty when all are default.
    pub fn labels(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(s) = &self.status {
            out.push(s.clone());
        }
        if let Some(t) = &self.trust {
            out.push(t.clone());
        }
        if self.stale_after_malformed == Some(true) {
            out.push("malformed stale_after".to_string());
        } else if self.stale == Some(true) {
            out.push("stale".to_string());
        }
        out
    }
}

/// Keep partial events visible in `get` history without granting trust.
/// OKF 0.3's `verified()` discards events without a timestamp.
pub(crate) fn verification_events(fm: &Frontmatter) -> Vec<okf::trust::Verification> {
    fm.get("verified")
        .map_or_else(Vec::new, okf::trust::Verification::list_from_value)
}

/// Canonical spelling of a trust tier, for filters and distributions.
pub fn tier_name(tier: TrustTier) -> &'static str {
    match tier {
        TrustTier::Unverified => "unverified",
        TrustTier::MachineConfirmed => "machine-confirmed",
        TrustTier::HumanReviewed => "human-reviewed",
    }
}

/// The tier names a `--trust` filter accepts, in ascending order of confidence.
pub const TIER_NAMES: [&str; 3] = ["unverified", "machine-confirmed", "human-reviewed"];

/// Parses a `--today YYYY-MM-DD` value, falling back to the current instant when no
/// flag was given.
///
/// Staleness is the one okq predicate whose answer depends on the clock, so the
/// flag exists to make it reproducible (ADR-0014): same bundle plus same
/// `--today` gives the same answer.
pub fn resolve_today(flag: Option<&str>) -> Result<Option<DateTime>, crate::error::AppError> {
    match flag {
        Some(raw) => Date::parse(raw.trim())
            .map(|d| Some(d.to_utc_datetime()))
            .ok_or_else(|| {
                crate::error::AppError::Usage(format!(
                    "--today must be an ISO date (YYYY-MM-DD), got {raw:?}"
                ))
            }),
        None => Ok(DateTime::now_utc()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use okf::Document;

    fn fm(yaml: &str) -> Frontmatter {
        let text = format!("---\n{yaml}\n---\n\n# T\n");
        Document::parse(&text).unwrap().frontmatter
    }

    fn today() -> Option<DateTime> {
        Date::parse("2026-08-02").map(|d| d.to_utc_datetime())
    }

    #[test]
    fn no_trust_frontmatter_is_all_default() {
        let t = ConceptTrust::from_frontmatter(&fm("type: doc"), today());
        assert!(t.is_default());
        assert_eq!(serde_json::to_string(&t).unwrap(), "{}");
    }

    #[test]
    fn bare_verified_mapping_counts_as_one_event() {
        // §5.2: a bare `{by, at}` mapping MUST read as a one-element list.
        let t = ConceptTrust::from_frontmatter(
            &fm("type: doc\nverified: { by: 'human:mike', at: 2026-07-14 }"),
            today(),
        );
        assert_eq!(t.trust.as_deref(), Some("human-reviewed"));
    }

    #[test]
    fn human_verifier_outranks_machine() {
        let machine = ConceptTrust::from_frontmatter(
            &fm("type: doc\nverified:\n  - { by: 'process:nightly', at: 2026-07-01 }"),
            today(),
        );
        assert_eq!(machine.trust.as_deref(), Some("machine-confirmed"));

        let mixed = ConceptTrust::from_frontmatter(
            &fm(
                "type: doc\nverified:\n  - { by: 'process:nightly', at: 2026-07-01 }\n  - { by: 'human:mike', at: 2026-07-02 }",
            ),
            today(),
        );
        assert_eq!(mixed.trust.as_deref(), Some("human-reviewed"));
    }

    #[test]
    fn unknown_status_is_reported_verbatim() {
        let t = ConceptTrust::from_frontmatter(&fm("type: doc\nstatus: active"), today());
        assert_eq!(t.status.as_deref(), Some("active"));
    }

    #[test]
    fn stable_status_is_omitted() {
        let t = ConceptTrust::from_frontmatter(&fm("type: doc\nstatus: stable"), today());
        assert_eq!(t.status, None);
    }

    #[test]
    fn staleness_compares_against_today() {
        let past = fm("type: doc\nstale_after: 2026-01-01");
        let future = fm("type: doc\nstale_after: 2099-01-01");
        assert_eq!(
            ConceptTrust::from_frontmatter(&past, today()).stale,
            Some(true)
        );
        assert_eq!(ConceptTrust::from_frontmatter(&future, today()).stale, None);
        // No `today` at all: staleness is not evaluated.
        assert_eq!(ConceptTrust::from_frontmatter(&past, None).stale, None);
    }

    #[test]
    fn malformed_trust_frontmatter_degrades_to_defaults() {
        for yaml in [
            "type: doc\nverified: yesterday",
            "type: doc\nverified: [1, 2, 3]",
            "type: doc\ngenerated: sometime",
        ] {
            let t = ConceptTrust::from_frontmatter(&fm(yaml), today());
            assert!(t.is_default(), "{yaml:?} should degrade to defaults");
        }
    }

    #[test]
    fn labels_list_non_defaults_in_order() {
        let t = ConceptTrust::from_frontmatter(
            &fm(
                "type: doc\nstatus: draft\nverified: { by: 'human:mike', at: 2026-02-01 }\nstale_after: 2026-01-01",
            ),
            today(),
        );
        assert_eq!(t.labels(), ["draft", "human-reviewed", "stale"]);
    }

    #[test]
    fn today_flag_must_be_an_iso_date() {
        assert!(resolve_today(Some("2026-08-02")).unwrap().is_some());
        assert!(resolve_today(Some("last tuesday")).is_err());
    }
}

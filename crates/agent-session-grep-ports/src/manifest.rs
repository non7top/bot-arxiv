//! Structured provider adapter declarations required by RFC-0002 §6.

use crate::capability::{ProviderCapability, ProviderCapabilityMatrix, ProviderMaturity};

/// How an adapter consumes a provider source in production (RFC-0002 §7 bounded
/// ingestion). The manifest declares the mode so limits are honest and machine
/// readable instead of an implicit implementation detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamingSupport {
    /// The source is parsed incrementally line-by-line; memory is bounded by
    /// `max_record_size` (the largest single record), not by file size.
    RecordStream,
    /// One JSON document whose array elements are parsed one at a time; memory is
    /// bounded by `max_record_size` (the largest element), not by file size. A
    /// damaged document keeps the complete elements read before the damage.
    ElementStream,
    /// The format requires a complete payload (Markdown, SQLite); production
    /// reads are hard-capped by `max_source_size`.
    BoundedWholeSource,
}

/// Maximum one-line/record allocation for streaming text adapters (128 MiB).
///
/// A record over this size is skipped with a diagnostic naming its size. One record is held
/// about three times while it is read, decoded and parsed.
pub const STREAM_RECORD_MAX_BYTES: u64 = 128 * 1024 * 1024;
/// Maximum complete Markdown source (and Hermes `state.db`) accepted by whole-source
/// adapters (32 MiB). Single-document JSON is streamed and has no such cap.
pub const JSON_FAMILY_MAX_SOURCE_BYTES: u64 = 32 * 1024 * 1024;
/// Maximum SQLite source copied through the bounded whole-source path (1 GiB).
pub const SQLITE_MAX_SOURCE_BYTES: u64 = 1024 * 1024 * 1024;

/// Directory for temporary copies of SQLite sources.
///
/// `TMPDIR` wins when set; otherwise `/var/tmp` (disk-backed) where it is writable, because
/// the default `/tmp` is often RAM-backed and a copy of a large database would fill memory.
pub fn sqlite_scratch_dir() -> std::path::PathBuf {
    let var_tmp = std::path::Path::new("/var/tmp");
    if cfg!(unix) && std::env::var_os("TMPDIR").is_none() && var_tmp.is_dir() {
        let probe = var_tmp.join(format!("asg-probe-{}", std::process::id()));
        if std::fs::File::create(&probe).is_ok() {
            let _ = std::fs::remove_file(&probe);
            return var_tmp.to_path_buf();
        }
    }
    std::env::temp_dir()
}

/// Machine-readable metadata for one implemented provider adapter.
///
/// The capability row, provider id, current maturity, and current variant are
/// projected from [`ProviderCapabilityMatrix::current`] by [`manifest_for`].
/// Adapters supply only evidence that is not part of the capability matrix.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AdapterManifest {
    /// Canonical provider id.
    pub provider_id: String,
    /// Variants supported by this adapter implementation.
    pub supported_variants: Vec<String>,
    /// Current evidence-backed maturity, independent from target maturity.
    pub maturity: ProviderMaturity,
    /// Authoritative per-field capability row for this provider.
    pub capabilities: ProviderCapability,
    /// Revision from a provider golden fixture's `PROVENANCE.md`, if one exists.
    pub fixture_revision: Option<u32>,
    /// Named targets from successful certification workflow runs.
    pub last_certified_targets: Vec<String>,
    /// Concise, user-relevant limits of the current adapter implementation.
    pub known_limitations: Vec<String>,
    /// Production source-consumption mode for the supported variant.
    pub streaming_support: StreamingSupport,
    /// Maximum accepted source size when the format requires whole-source
    /// parsing (`BoundedWholeSource`). `None` means total size is not the
    /// memory bound (record streaming).
    pub max_source_size: Option<u64>,
    /// Maximum in-memory record/line size for streaming text variants
    /// (`RecordStream`). `None` for whole-source adapters.
    pub max_record_size: Option<u64>,
}

/// Classify each implemented adapter by its source format. This is the single
/// source of truth for the manifest's streaming/limit fields; adapters must not
/// override the mode per-instance (the format is a property of the provider).
fn source_consumption(provider_id: &str) -> (StreamingSupport, Option<u64>, Option<u64>) {
    match provider_id {
        // Single-document JSON (cline api-conversation-history array, hermes
        // session JSON): messages are parsed one array element at a time.
        "cline" | "hermes" => (
            StreamingSupport::ElementStream,
            None,
            Some(STREAM_RECORD_MAX_BYTES),
        ),
        // Markdown (aider chat history): the parser needs the complete document,
        // so production reads carry an honest hard cap.
        "aider" => (
            StreamingSupport::BoundedWholeSource,
            Some(JSON_FAMILY_MAX_SOURCE_BYTES),
            None,
        ),
        // SQLite databases (opencode.db, cursor vscdb) are buffered whole and
        // parsed read-only; the copy is hard-capped rather than unbounded.
        "opencode" | "cursor" => (
            StreamingSupport::BoundedWholeSource,
            Some(SQLITE_MAX_SOURCE_BYTES),
            None,
        ),
        // Line-delimited JSON transcripts: production parse streams records,
        // so memory is bounded by the largest record, not the file size.
        _ => (
            StreamingSupport::RecordStream,
            None,
            Some(STREAM_RECORD_MAX_BYTES),
        ),
    }
}

/// Build an adapter manifest from the authoritative capability matrix row.
///
/// This intentionally has no unknown-provider fallback: every implemented
/// adapter must have an explicit matrix row before it can expose a manifest.
pub fn manifest_for(
    provider_id: &str,
    fixture_revision: Option<u32>,
    known_limitations: &[&str],
) -> AdapterManifest {
    let capabilities = ProviderCapabilityMatrix::current()
        .providers
        .into_iter()
        .find(|capability| capability.provider_id == provider_id)
        .unwrap_or_else(|| panic!("provider `{provider_id}` has no capability matrix entry"));
    let supported_variants = if capabilities.variant_id.is_empty() {
        Vec::new()
    } else {
        vec![capabilities.variant_id.clone()]
    };
    let (streaming_support, max_source_size, max_record_size) =
        source_consumption(&capabilities.provider_id);

    AdapterManifest {
        provider_id: capabilities.provider_id.clone(),
        supported_variants,
        maturity: capabilities.maturity,
        capabilities,
        fixture_revision,
        last_certified_targets: Vec::new(),
        known_limitations: known_limitations
            .iter()
            .map(|limitation| (*limitation).to_string())
            .collect(),
        streaming_support,
        max_source_size,
        max_record_size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMPLEMENTED_PROVIDERS: [&str; 14] = [
        "claude-code",
        "codex",
        "grok-build",
        "antigravity",
        "opencode",
        "pi",
        "hermes",
        "cursor",
        "kimi-code",
        "openclaw",
        "qoder",
        "tencent-codebuddy",
        "cline",
        "aider",
    ];

    fn fixture_revision(provider_id: &str) -> Option<u32> {
        // All 14 implemented providers carry a golden fixture (revision 1);
        // the two deferred providers (deepseek-harness/zcode) are not in this list.
        match provider_id {
            "claude-code" | "codex" | "grok-build" | "antigravity" | "opencode" | "pi"
            | "hermes" | "cursor" | "kimi-code" | "openclaw" | "qoder" | "tencent-codebuddy"
            | "cline" | "aider" => Some(1),
            _ => None,
        }
    }

    #[test]
    fn implemented_manifests_match_authoritative_capability_rows() {
        let matrix = ProviderCapabilityMatrix::current();

        for provider_id in IMPLEMENTED_PROVIDERS {
            let manifest = manifest_for(provider_id, fixture_revision(provider_id), &[]);
            let capability = matrix
                .find(provider_id)
                .unwrap_or_else(|| panic!("missing matrix row for {provider_id}"));

            assert_eq!(manifest.provider_id, capability.provider_id);
            assert_eq!(
                manifest.supported_variants.as_slice(),
                std::slice::from_ref(&capability.variant_id)
            );
            assert_eq!(manifest.maturity, capability.maturity);
            assert_eq!(&manifest.capabilities, capability);
            assert_eq!(manifest.maturity, ProviderMaturity::Experimental);
            assert!(manifest.last_certified_targets.is_empty());
            // Every implemented adapter declares a bounded ingestion mode and
            // exactly one matching limit (record cap for streaming, source cap
            // for whole-source formats) — RFC-0002 §7 honesty, never unbounded.
            match manifest.streaming_support {
                StreamingSupport::RecordStream | StreamingSupport::ElementStream => {
                    assert!(
                        manifest.max_record_size.is_some() && manifest.max_source_size.is_none(),
                        "{provider_id}: a stream must declare max_record_size only"
                    );
                }
                StreamingSupport::BoundedWholeSource => {
                    assert!(
                        manifest.max_source_size.is_some() && manifest.max_record_size.is_none(),
                        "{provider_id}: whole source must declare max_source_size only"
                    );
                }
            }
        }
    }

    #[test]
    fn source_consumption_classifies_formats_honestly() {
        // JSONL transcripts stream records, single-document JSON streams array
        // elements; Markdown/SQLite carry an explicit hard cap. This is the
        // release-blocking RFC-0002 §7 honesty contract: no adapter may silently
        // claim streaming while its parser needs the complete source.
        for provider_id in IMPLEMENTED_PROVIDERS {
            let manifest = manifest_for(provider_id, fixture_revision(provider_id), &[]);
            let line_based = matches!(
                provider_id,
                "claude-code"
                    | "codex"
                    | "grok-build"
                    | "antigravity"
                    | "pi"
                    | "kimi-code"
                    | "openclaw"
                    | "qoder"
                    | "tencent-codebuddy"
            );
            let expected = if line_based {
                StreamingSupport::RecordStream
            } else if matches!(provider_id, "cline" | "hermes") {
                StreamingSupport::ElementStream
            } else {
                StreamingSupport::BoundedWholeSource
            };
            assert_eq!(manifest.streaming_support, expected, "{provider_id}");
        }
    }

    #[test]
    fn only_provenance_backed_fixture_revisions_are_declared() {
        for provider_id in IMPLEMENTED_PROVIDERS {
            let manifest = manifest_for(provider_id, fixture_revision(provider_id), &[]);
            assert_eq!(
                manifest.fixture_revision,
                Some(1),
                "{provider_id} should carry fixture_revision 1"
            );
        }
    }

    #[test]
    fn json_serialization_contains_every_rfc_field() {
        let manifest = manifest_for(
            "claude-code",
            Some(1),
            &["tool activity extraction is partial"],
        );
        let json = serde_json::to_value(&manifest).expect("manifest must serialize");

        for field in [
            "provider_id",
            "supported_variants",
            "maturity",
            "capabilities",
            "fixture_revision",
            "last_certified_targets",
            "known_limitations",
            "streaming_support",
            "max_source_size",
            "max_record_size",
        ] {
            assert!(json.get(field).is_some(), "missing JSON field `{field}`");
        }

        let round_trip: AdapterManifest =
            serde_json::from_value(json).expect("manifest must deserialize");
        assert_eq!(round_trip, manifest);
    }

    #[test]
    fn sqlite_scratch_dir_is_an_existing_directory() {
        assert!(sqlite_scratch_dir().is_dir());
    }
}

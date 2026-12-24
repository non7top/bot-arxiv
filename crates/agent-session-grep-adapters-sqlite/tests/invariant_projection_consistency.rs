//! Projection invariants (adapters-sqlite layer): the search projection of a message is its
//! whole body, so a word anywhere in a long message is found and shown.
//!
//! - The FTS projection is not a prefix: a term far past the old 16,000-character cap is
//!   searchable (issue 19);
//! - the catalog keeps the provider's full text, and `get`/`show` read it;
//! - the write path (commit triple) and the rebuild path (re-projection from the catalog
//!   payload) must produce the same projection, or the current-check diverges between them.

use agent_session_grep_adapters_sqlite::SqliteStore;
use agent_session_grep_application::{App, AppRequest, AppResponse, ResponseBudget};
use agent_session_grep_domain::{IdKind, StableId};
use agent_session_grep_ports::{
    CatalogStore, NoResumeClaims, RetrievalMode, SearchFacets, SearchFilters, SearchIndex,
};

fn sid(tag: &str) -> StableId {
    StableId::native(IdKind::Message, tag)
}

/// A long message body: `headneedle` is at the start, `tailneedle` far past 16,000 characters.
fn long_body() -> String {
    let head = format!("headneedle {}", "filler".repeat(20_000 / 6));
    let full = format!("{head} tailneedle");
    assert!(
        full.chars().count() > 16_000,
        "fixture must exceed the former projection cap"
    );
    full
}

fn payload(full: &str) -> Vec<u8> {
    serde_json::json!({
        "role": "user",
        "text": full,
        "timestamp": "2026-08-24T00:00:00Z",
    })
    .to_string()
    .into_bytes()
}

#[test]
fn whole_body_projection_is_identical_across_write_and_rebuild_paths() {
    let store = SqliteStore::open_in_memory().unwrap();
    let id = sid("projection-message");
    let full = long_body();

    let entries = [(id.clone(), payload(&full), full.clone())];
    assert!(store.commit_batch_if_changed(&entries).unwrap());

    assert_eq!(store.query("headneedle", 10).unwrap().len(), 1);
    assert_eq!(
        store.query("tailneedle", 10).unwrap().len(),
        1,
        "a term past the old cap must be indexed"
    );
    let stored = store.get(&id).unwrap().unwrap();
    assert!(
        String::from_utf8_lossy(&stored).contains("tailneedle"),
        "catalog must keep the full provider text"
    );

    // Rebuild re-projects from the catalog payload: it must match the write path, or the
    // current-check diverges and resync keeps advancing the generation.
    store.rebuild_index().unwrap();
    assert_eq!(store.query("headneedle", 10).unwrap().len(), 1);
    assert_eq!(
        store.query("tailneedle", 10).unwrap().len(),
        1,
        "rebuild must index the whole body too"
    );
    let stored_after = store.get(&id).unwrap().unwrap();
    assert!(
        String::from_utf8_lossy(&stored_after).contains("tailneedle"),
        "rebuild must not rewrite the authoritative full-text payload"
    );

    let generation = store.active_generation().unwrap();
    assert!(
        !store.commit_batch_if_changed(&entries).unwrap(),
        "recommitting the same long message must be current"
    );
    assert_eq!(store.active_generation().unwrap(), generation);
}

#[test]
fn app_search_and_get_both_cover_the_whole_body() {
    let store = SqliteStore::open_in_memory().unwrap();
    let id = sid("projection-app-message");
    let full = long_body();
    let entries = [(id.clone(), payload(&full), full.clone())];
    assert!(store.commit_batch_if_changed(&entries).unwrap());

    let app = App::with_resume_semantic(&store, &store, NoResumeClaims, &store);
    for query in ["headneedle", "tailneedle"] {
        let response = app
            .handle(AppRequest::Search {
                query: query.into(),
                filters: SearchFilters::default(),
                facets: SearchFacets::default(),
                limit: 10,
                cursor: None,
                budget: ResponseBudget::default(),
                include_system: true,
                group_by_session: false,
                mode: RetrievalMode::Lexical,
                query_embedding: None,
            })
            .unwrap();
        let AppResponse::Search { hits, .. } = response else {
            panic!("search expected");
        };
        assert_eq!(hits.len(), 1, "query {query:?} must find the long message");
    }

    let response = app.handle(AppRequest::Get { id }).unwrap();
    let AppResponse::Get { payload } = response else {
        panic!("get expected");
    };
    let payload = payload.expect("committed entity must be readable");
    assert!(
        String::from_utf8_lossy(&payload).contains("tailneedle"),
        "get must return the full authoritative body"
    );
}

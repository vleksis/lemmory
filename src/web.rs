use std::sync::Arc;

use axum::Router;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::get;
use minijinja::Environment;
use tower_http::services::ServeDir;

use crate::EntryId;
use crate::preview::EntryCard;
use crate::preview::HtmlCard;
use crate::preview::SenseCardKind;
use crate::preview::create_env;
use crate::preview::render_sense_html;
use crate::preview::render_vocabulary_index_html;
use crate::vocabulary::SenseId;
use crate::vocabulary::Vocabulary;

#[derive(Debug, Clone)]
struct App {
    vocabulary: Arc<Vocabulary>,
    env: Arc<Environment<'static>>,
}

pub fn app(vocabulary: Vocabulary) -> Router {
    let vocabulary = Arc::new(vocabulary);
    let env = Arc::new(create_env().unwrap());

    let state = App { vocabulary, env };

    Router::new()
        .route("/", get(vocabulary_index))
        .route("/senses/{id}", get(sense_card))
        .route("/entries/{id}", get(entry_card))
        .nest_service("/experimental", ServeDir::new("templates/demo"))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}

async fn vocabulary_index(State(app): State<App>) -> Result<Html<String>, (StatusCode, String)> {
    render_vocabulary_index_html(&app.env, &app.vocabulary)
        .map(Html)
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render vocabulary index: {error}"),
            )
        })
}

#[derive(Debug, serde::Deserialize)]
struct SenseQuery {
    #[serde(default)]
    view: SenseCardKind,
}

async fn sense_card(
    State(app): State<App>,
    Path(id): Path<SenseId>,
    Query(query): Query<SenseQuery>,
) -> Result<Html<String>, (StatusCode, String)> {
    let sense = app
        .vocabulary
        .get_sense(id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Sense {id} not found")))?;

    render_sense_html(&app.env, sense, query.view)
        .map(Html)
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render sense {id}: {error}"),
            )
        })
}

async fn entry_card(
    State(app): State<App>,
    Path(id): Path<EntryId>,
) -> Result<Html<String>, (StatusCode, String)> {
    let entry = app
        .vocabulary
        .get_entry(id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Entry {id} not found")))?;

    let card = EntryCard::from(entry);
    card.render_html(&app.env).map(Html).map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to render entry {id}: {error}"),
        )
    })
}

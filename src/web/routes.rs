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

use super::environment::create_environment;
use super::templates::HtmlPage;
use super::views::EntryCard;
use super::views::SenseCardKind;
use super::views::VocabularyIndex;
use super::views::render_sense_html;
use crate::EntryId;
use crate::vocabulary::SenseId;
use crate::vocabulary::Vocabulary;

#[derive(Debug, Clone)]
pub struct App {
    vocabulary: Arc<Vocabulary>,
    env: Arc<Environment<'static>>,
}

impl App {
    pub fn new(vocabulary: Vocabulary) -> Result<Self, minijinja::Error> {
        Ok(Self {
            vocabulary: Arc::new(vocabulary),
            env: Arc::new(create_environment()?),
        })
    }

    pub fn into_router(self) -> Router {
        Router::new()
            .route("/", get(vocabulary_index))
            .route("/senses/{id}", get(sense_card))
            .route("/entries/{id}", get(entry_card))
            .nest_service("/static", ServeDir::new("static"))
            .with_state(self)
    }
}

async fn vocabulary_index(State(app): State<App>) -> Result<Html<String>, (StatusCode, String)> {
    VocabularyIndex::from(app.vocabulary.as_ref())
        .render_html(&app.env)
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

use std::sync::Arc;

use axum::Router;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::get;
use minijinja::Environment;
use minijinja::UndefinedBehavior;
use minijinja::context;
use minijinja::value::Serde;
use tower_http::services::ServeDir;
use tower_http::services::ServeFile;

use crate::preview::SenseCardCloze;
use crate::preview::SenseCardFull;
use crate::preview::SenseCardRecognition;
use crate::preview::SenseCardRecognitionWithExamples;
use crate::vocabulary::SenseId;
use crate::vocabulary::Vocabulary;

#[derive(Debug, Clone)]
struct App {
    vocabulary: Arc<Vocabulary>,
    env: Arc<Environment<'static>>,
}

fn get_env() -> Result<Environment<'static>, minijinja::Error> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);

    env.add_template("base.html", include_str!("../templates/base.html"))?;
    env.add_template(
        "macro/example.html",
        include_str!("../templates/macro/example.html"),
    )?;

    env.add_template(
        "sense-cloze.html",
        include_str!("../templates/sense-cloze.html"),
    )?;
    env.add_template(
        "sense-full.html",
        include_str!("../templates/sense-full.html"),
    )?;
    env.add_template(
        "sense-recognition.html",
        include_str!("../templates/sense-recognition.html"),
    )?;
    env.add_template(
        "sense-recognition-with-examples.html",
        include_str!("../templates/sense-recognition-with-examples.html"),
    )?;

    Ok(env)
}

pub fn app(vocabulary: Vocabulary) -> Router {
    let vocabulary = Arc::new(vocabulary);
    let env = Arc::new(get_env().unwrap());

    let state = App { vocabulary, env };

    Router::new()
        .route_service("/", ServeFile::new("templates/demo/index.html"))
        .route("/senses/{id}", get(sense_card))
        .nest_service("/experimental", ServeDir::new("templates/demo"))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SenseCardKind {
    #[default]
    Full,
    Recognition,
    RecognitionWithExamples,
    Cloze,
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

    match query.view {
        SenseCardKind::Cloze => {
            let sense = SenseCardCloze::from(sense);
            app.env
                .get_template("sense-cloze.html")
                .unwrap()
                .render(context!(sense => Serde(sense)))
        }
        SenseCardKind::Full => {
            let sense = SenseCardFull::from(sense);
            app.env
                .get_template("sense-full.html")
                .unwrap()
                .render(context! {sense => Serde(sense)})
        }
        SenseCardKind::Recognition => {
            let sense = SenseCardRecognition::from(sense);
            app.env
                .get_template("sense-recognition.html")
                .unwrap()
                .render(context! {sense => Serde(sense)})
        }
        SenseCardKind::RecognitionWithExamples => {
            let sense = SenseCardRecognitionWithExamples::from(sense);
            app.env
                .get_template("sense-recognition-with-examples.html")
                .unwrap()
                .render(context! {sense => Serde(sense)})
        }
    }
    .map(Html)
    .map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to render sense {id}: {error}"),
        )
    })
}

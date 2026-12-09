use minijinja::Environment;
use minijinja::UndefinedBehavior;

use super::templates::BaseLayout;
use super::templates::ExampleMacro;
use super::templates::HtmlTemplate;
use super::views::EntryCard;
use super::views::SenseCardCloze;
use super::views::SenseCardFull;
use super::views::SenseCardRecognition;
use super::views::SenseCardRecognitionWithExamples;
use super::views::VocabularyIndex;

pub fn create_environment() -> Result<Environment<'static>, minijinja::Error> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);

    BaseLayout::register(&mut env)?;
    ExampleMacro::register(&mut env)?;

    VocabularyIndex::register(&mut env)?;
    EntryCard::register(&mut env)?;
    SenseCardFull::register(&mut env)?;
    SenseCardRecognition::register(&mut env)?;
    SenseCardRecognitionWithExamples::register(&mut env)?;
    SenseCardCloze::register(&mut env)?;

    Ok(env)
}

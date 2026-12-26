#![cfg(all(feature = "english", not(target_family = "wasm")))]

use lingua::{Language, LanguageDetectorBuilder};

#[test]
fn detection_works_after_unloading() {
    let build = || LanguageDetectorBuilder::from_languages(&[Language::English]).build();
    let detector = build();
    let other = build();
    let text = "languages are awesome";
    assert_eq!(detector.detect_language_of(text), Some(Language::English));

    detector.unload_language_models();
    assert_eq!(detector.detect_language_of(text), Some(Language::English));

    detector.unload_language_models();
    assert_eq!(other.detect_language_of(text), Some(Language::English));
}

//! The catalog the crate carries is the sheet's catalog: it names the module and the kind `Sound`, which extends `AudioObject`.
//!
//! Pattern: Specification (tests).
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_sound::CATALOG).expect("the catalog is JSON")
}

#[test]
fn the_catalog_names_the_module_and_the_sound_kind() {
    let c = catalog();
    assert_eq!(c["module"], "sound");
    let kinds = c["kinds"].as_array().expect("kinds");
    assert_eq!(kinds.len(), 1);
    assert_eq!(kinds[0]["kind"], "sounds");
    assert_eq!(kinds[0]["object"], "Sound");
}

#[test]
fn sound_extends_audio_object_and_nothing_else() {
    let c = catalog();
    assert_eq!(c["kinds"][0]["extends"], serde_json::json!(["AudioObject"]));
}

#[test]
fn delete_is_the_persons_act_and_needs_the_revision() {
    let c = catalog();
    let words = c["kinds"][0]["words"].as_array().expect("words");
    let delete = words
        .iter()
        .find(|w| w["word"] == "delete")
        .expect("delete");
    assert_eq!(delete["human_only"], true);
    assert_eq!(delete["expect"], "required");
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_sound::CATALOG,
        generated,
        "run `fs-blueprint commands` and copy catalog/commands.json to crates/fs-sound/data/"
    );
}

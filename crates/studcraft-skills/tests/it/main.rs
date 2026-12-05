//! Loading skills and rules from folders, and the `studcraft.skills.*` command logic.
// Test helpers unwrap like the tests do (clippy only exempts `#[test]` functions themselves),
// as the other crates' `tests/it/main.rs` files do.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use studcraft_skills::commands::{get_in, instructions_in, list_in};
use studcraft_skills::{Kind, Library};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh, empty folder for one test.
fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studcraft-skills-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn front(name: &str, kind: &str, extra: &str) -> String {
    format!("---\nname: {name}\ndescription: d\nkind: {kind}\nversion: 1\n{extra}---\nText of {name}\n")
}

fn names(v: &Value) -> Vec<String> {
    v["items"].as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap().to_string()).collect()
}

#[test]
fn shipped_examples_load_and_are_listed() {
    let lib = Library::load(&repo_root());
    assert!(lib.warnings.is_empty(), "{:?}", lib.warnings);
    let out = list_in(&lib, &json!({})).unwrap();
    let items = out["items"].as_array().unwrap();
    for (name, kind) in [("example-skill", "skill"), ("example-rule", "rule")] {
        let item = items.iter().find(|i| i["name"] == name).unwrap();
        assert_eq!(item["kind"], kind);
        assert_eq!(item["example"], true);
        assert!(item.get("text").is_none(), "list gives frontmatter only");
    }
}

#[test]
fn broken_files_are_skipped_with_a_warning() {
    let root = scratch("broken");
    write(root.join("skills/good/SKILL.md"), &front("good", "skill", ""));
    write(root.join("skills/no-frontmatter/SKILL.md"), "just text\n");
    write(root.join("skills/wrong-name/SKILL.md"), &front("other", "skill", ""));
    write(root.join("skills/no-description/SKILL.md"), "---\nname: no-description\nkind: skill\nversion: 1\n---\n");
    write(root.join("skills/empty-folder/notes.txt"), "");
    write(root.join("rules/wrong-kind.md"), &front("wrong-kind", "skill", ""));
    write(root.join("rules/bad-flag.md"), &front("bad-flag", "rule", "enabled: maybe\n"));
    write(root.join("rules/ok.md"), &front("ok", "rule", ""));
    let lib = Library::load(&root);
    let loaded: Vec<&str> = lib.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(loaded, ["good", "ok"]);
    assert!(lib.warnings.len() >= 6, "{:?}", lib.warnings);
}

#[test]
fn list_filters_and_hides_disabled_entries() {
    let root = scratch("filter");
    write(root.join("skills/shop/SKILL.md"), &front("shop", "skill", "applies_to: [gui, shop]\n"));
    write(root.join("skills/old/SKILL.md"), &front("old", "skill", "enabled: false\n"));
    write(root.join("rules/sizes.md"), &front("sizes", "rule", "applies_to:\n  - gui\n"));
    let lib = Library::load(&root);
    let all = names(&list_in(&lib, &json!({})).unwrap());
    assert!(all.contains(&"shop".into()) && all.contains(&"sizes".into()));
    assert!(!all.contains(&"old".into()), "disabled is hidden by default");
    assert!(names(&list_in(&lib, &json!({"include_disabled": true})).unwrap()).contains(&"old".into()));
    assert_eq!(names(&list_in(&lib, &json!({"kind": "rule"})).unwrap()), ["sizes"]);
    assert_eq!(names(&list_in(&lib, &json!({"applies_to": "shop"})).unwrap()), ["shop"]);
}

#[test]
fn agent_instructions_name_the_gui_skills_and_rules_that_are_on() {
    let root = scratch("instructions");
    write(
        root.join("skills/shop/SKILL.md"),
        &front(
            "shop",
            "skill",
            "applies_to: [gui]
",
        ),
    );
    write(
        root.join("skills/old/SKILL.md"),
        &front(
            "old",
            "skill",
            "applies_to: [gui]
enabled: false
",
        ),
    );
    write(
        root.join("skills/sound/SKILL.md"),
        &front(
            "sound",
            "skill",
            "applies_to: [audio]
",
        ),
    );
    write(
        root.join("rules/sizes.md"),
        &front(
            "sizes",
            "rule",
            "applies_to: [gui]
",
        ),
    );
    let out = instructions_in(&Library::load(&root), &json!({})).unwrap();
    assert_eq!(out["skills"], json!(["shop"]), "only skills that are on and for gui");
    assert_eq!(out["rules"], json!(["sizes"]));
    // One call holds every one of them in full, so an agent reads nothing else.
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("### Skill `shop`") && text.contains("Text of shop") && text.contains("Text of sizes"));
    assert!(!text.contains("Text of old") && !text.contains("Text of sound"), "off or not for gui: left out");
    assert!(instructions_in(&Library::default(), &json!({"x": 1})).is_err());
}

#[test]
fn the_shipped_instructions_copy_each_gui_skill_and_rule_once_without_the_examples() {
    let out = instructions_in(&Library::load(&repo_root()), &json!({})).unwrap();
    let text = out["text"].as_str().unwrap();
    for heading in
        ["### Skill `gui-position-and-size`", "### Rule `gui-sizing-rules`", "### Skill `gui-from-reference`", "### Rule `gui-style-rules`"]
    {
        assert_eq!(text.matches(heading).count(), 1, "{heading} once");
    }
    assert!(!text.contains("example-skill") && !text.contains("example-rule"), "examples aren't guidance");
    assert!(text.contains("call this command only once"));
}

#[test]
fn get_reads_text_and_references_on_request() {
    let root = scratch("get");
    write(root.join("skills/shop/SKILL.md"), &front("shop", "skill", ""));
    write(root.join("skills/shop/references/sizes.md"), "Sizes reference\n");
    write(root.join("rules/shop.md"), &front("shop", "rule", ""));
    let lib = Library::load(&root);
    let skill = get_in(&lib, &json!({"name": "shop"})).unwrap();
    assert_eq!(skill["kind"], "skill", "a skill wins over a rule of the same name");
    assert!(skill["text"].as_str().unwrap().contains("Text of shop"));
    assert_eq!(skill["references"], json!(["sizes.md"]));
    let rule = get_in(&lib, &json!({"name": "shop", "kind": "rule"})).unwrap();
    assert_eq!(rule["kind"], "rule");
    let reference = get_in(&lib, &json!({"name": "shop", "reference": "sizes.md"})).unwrap();
    assert!(reference["text"].as_str().unwrap().contains("Sizes reference"));
    // Only listed reference files can be read: no way out of the folder.
    assert!(get_in(&lib, &json!({"name": "shop", "reference": "../SKILL.md"})).is_err());
    assert!(get_in(&lib, &json!({"name": "shop", "kind": "rule", "reference": "sizes.md"})).is_err());
}

#[test]
fn bad_params_are_refused_not_panics() {
    let lib = Library::load(&repo_root());
    let junk = [
        json!(5),
        json!("x"),
        json!([1]),
        json!({"kind": "tool"}),
        json!({"kind": 3}),
        json!({"applies_to": [1]}),
        json!({"include_disabled": "yes"}),
    ];
    for p in &junk {
        assert!(list_in(&lib, p).is_err(), "list accepted {p}");
    }
    for p in [
        json!({}),
        json!({"name": 1}),
        json!({"name": "missing"}),
        json!({"name": "example-skill", "reference": 1}),
        json!({"name": "example-skill", "kind": "x"}),
    ] {
        assert!(get_in(&lib, &p).is_err(), "get accepted {p}");
    }
    assert!(list_in(&Library::default(), &Value::Null).is_ok(), "an empty library lists nothing");
    assert_eq!(Kind::parse("rule"), Some(Kind::Rule));
}

#[test]
fn the_shipped_sizing_skill_and_rule_are_always_on_and_copied_into_the_instructions() {
    let lib = Library::load(&repo_root());
    assert!(lib.warnings.is_empty(), "{:?}", lib.warnings);
    for (name, kind) in [("gui-position-and-size", Kind::Skill), ("gui-sizing-rules", Kind::Rule)] {
        let e = lib.find(name, Some(kind)).unwrap();
        assert!(e.required && e.enabled, "{name}");
    }
    for name in ["gui-from-reference", "gui-style-rules"] {
        assert!(lib.find(name, None).is_some_and(|e| e.enabled && !e.required), "{name} is shipped, on, and can be turned off");
    }
    let out = instructions_in(&lib, &json!({})).unwrap();
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("### Skill `gui-position-and-size`") && text.contains("Decide the size budget first"));
    assert!(text.contains("### Rule `gui-sizing-rules`") && text.contains("Never make a tap target smaller than 44"));
    assert!(out["skills"].as_array().unwrap().iter().any(|s| s == "gui-position-and-size"));
}

#[test]
fn a_required_file_switched_off_in_its_frontmatter_still_counts_as_on() {
    let root = scratch("required");
    write(root.join("rules/gui-sizing-rules.md"), &front("gui-sizing-rules", "rule", "applies_to: [gui]\nenabled: false\n"));
    let lib = Library::load(&root);
    let out = instructions_in(&lib, &json!({})).unwrap();
    assert_eq!(out["rules"], json!(["gui-sizing-rules"]));
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("Text of gui-sizing-rules"));
    assert!(text.contains("`gui-position-and-size` is missing"), "a missing one is said, not skipped silently");
}

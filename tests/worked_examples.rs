use std::path::Path;
use std::process::Command;

fn replay(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name);
    let output = Command::new(env!("CARGO_BIN_EXE_typr"))
        .env_remove("RUST_LOG")
        .arg("--script")
        .arg(path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn signature_first() {
    let output = replay("signature-first.typr");
    let lines: Vec<_> = output.lines().collect();
    assert!(lines[1].ends_with(": (List Nat)"));
    assert!(lines[2].ends_with("=> unknown"));
    assert!(lines[4].ends_with("=> false"));
    assert_eq!(lines.last(), Some(&"[2, 4, 6]"));
}

#[test]
fn opaque_pipeline() {
    let output = replay("opaque-pipeline.typr");
    assert!(output.contains("h : Nat -> Nat"));
    assert!(output.contains("=> true"));
    assert!(output.contains("reason: Structural"));
    assert!(output.contains("g: explicit=[ProducesEven], body=false"));
    assert_eq!(output.lines().last(), Some("unknown"));
}

#[test]
fn collection_relations() {
    let output = replay("collection-relations.typr");
    let lines: Vec<_> = output.lines().collect();
    assert!(lines[3].starts_with("eq[semantic]"));
    assert!(lines[3].ends_with("=> false"));
    assert!(lines[4].starts_with("eq[permutation]"));
    assert!(lines[4].ends_with("=> false"));
    assert!(lines[5].starts_with("eq[set]"));
    assert!(lines[5].ends_with("=> true"));
    assert_eq!(lines[6], "reason: RelationKey");
    assert_eq!(lines.last(), Some(&"(canon (range 1 3))"));
}

#[test]
fn higher_order() {
    let output = replay("higher-order.typr");
    assert!(output.contains("lift_nat : Nat -> (-> Nat Bool)"));
    assert!(output.contains("=> true"));
    assert!(output.contains("reason: Structural"));
    assert_eq!(output.lines().last(), Some("unknown"));
}

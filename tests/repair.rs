use lau_construct_cli::*;

fn manifest(id: &str, dim: f64) -> RoomManifest {
    RoomManifest {
        room_id: id.into(),
        dimensions: [dim, 1.0, 1.0],
        max_tiles: 1,
        gravity_setting: 1.0,
        ensign_profile: None,
    }
}

#[test]
fn nothing_recorded_is_not_a_pass_and_no_trace_is_invented() {
    let d = ConstructDebug::new();
    let r = d.verify_conservation();
    assert!(!r.law_holds);
    assert!(!r.render().contains("PASS"));
    assert!(d.trace_message("never-sent").is_empty());
}

#[test]
fn control_characters_are_not_passed_to_the_terminal() {
    let t = Tile {
        id: "a\u{1b}[2J".into(),
        content: "x\n| PASS".into(),
        timestamp: 0,
    };
    assert!(!t.render().chars().any(char::is_control));
}

#[test]
fn deployments_are_checked_dated_and_ordered() {
    let mut d = ConstructDeployer::new();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(d.deploy_room(manifest("bad", bad)).is_err());
    }
    for id in ["f", "c", "a", "e", "b", "d"] {
        d.deploy_room(manifest(id, 1.0)).unwrap();
    }
    let list = d.list_deployments();
    let ids: Vec<_> = list.iter().map(|x| x.room_id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c", "d", "e", "f"]);
    assert!(list[0].deployed_at.parse::<u64>().unwrap() > 1_700_000_000);
}
